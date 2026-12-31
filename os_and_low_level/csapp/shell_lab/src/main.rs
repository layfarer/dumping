//! tsh: a tiny shell with job control
//!
//! No async signal handlers are installed. Signals are blocked in every thread
//! and received synchronously by one dedicated thread through `sigwait`, so
//! that thread may freely lock mutexes, allocate and print.

use std::collections::BTreeMap;
use std::io::{self, ErrorKind, Write};
use std::os::unix::process::CommandExt;
use std::process::{self, Command};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

use nix::errno::Errno;
use nix::sys::signal::{SigSet, Signal, killpg};
use nix::sys::wait::{WaitPidFlag, WaitStatus, waitpid};
use nix::unistd::Pid;

// ============================================================
// Output
// ============================================================

// `println!` panics when the write fails (e.g. closed pipe). A panic in the signal
// thread would leave nobody to reap children, so errors are ignored.
macro_rules! say {
    ($($arg:tt)*) => {{
        let _ = writeln!(io::stdout(), $($arg)*);
    }};
}

macro_rules! warn {
    ($($arg:tt)*) => {{
        let _ = writeln!(io::stderr(), $($arg)*);
    }};
}

// ============================================================
// Jobs
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Foreground,
    Background,
    Stopped,
}

impl std::fmt::Display for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Foreground => "foreground",
            Self::Background => "background",
            Self::Stopped => "stopped",
        })
    }
}

#[derive(Debug)]
struct Job {
    // Each job leads its own process group, so this is both PID and PGID
    pid: Pid,
    state: State,
    cmdline: String,
}

/// Jobs keyed by job ID, iterated in ascending order.
#[derive(Debug, Default)]
struct JobTable(BTreeMap<usize, Job>);

impl JobTable {
    fn add(&mut self, pid: Pid, state: State, cmdline: &str) -> usize {
        let jid = self.0.last_key_value().map_or(1, |(jid, _)| jid + 1);
        let cmdline = cmdline.to_owned();
        self.0.insert(
            jid,
            Job {
                pid,
                state,
                cmdline,
            },
        );
        jid
    }

    fn jid_of(&self, pid: Pid) -> Option<usize> {
        self.0
            .iter()
            .find(|(_, job)| job.pid == pid)
            .map(|(&jid, _)| jid)
    }

    fn foreground(&self) -> Option<Pid> {
        self.0
            .values()
            .find(|job| job.state == State::Foreground)
            .map(|job| job.pid)
    }

    /// Apply one status reported by `waitpid` to the table.
    fn update(&mut self, status: WaitStatus) {
        let Some(pid) = status.pid() else { return };
        let Some(jid) = self.jid_of(pid) else { return };

        match status {
            WaitStatus::Exited(..) => {
                self.0.remove(&jid);
            }
            WaitStatus::Signaled(_, signal, _) => {
                say!("Job [{jid}] ({pid}) terminated by signal {}", signal as i32);
                self.0.remove(&jid);
            }
            WaitStatus::Stopped(_, signal) => {
                say!("Job [{jid}] ({pid}) terminated by signal {}", signal as i32);
                if let Some(job) = self.0.get_mut(&jid) {
                    job.state = State::Stopped;
                }
            }
            // Resumed from outside (`kill -CONT`). Only Stopped jobs change
            // because `fg` and `bg` have already set the new state.
            WaitStatus::Continued(_) => {
                if let Some(job) = self.0.get_mut(&jid)
                    && job.state == State::Stopped
                {
                    job.state = State::Background;
                }
            }
            _ => {}
        }
    }
}

// ============================================================
// State shared between the REPL thread and the signal thread
// ============================================================

#[derive(Default)]
struct Shared {
    jobs: Mutex<JobTable>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, JobTable> {
        self.jobs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sleep until no job is in the foreground.
    fn wait_foreground(&self, jobs: MutexGuard<'_, JobTable>) {
        let _job = self
            .changed
            .wait_while(jobs, |jobs| jobs.foreground().is_some())
            .unwrap_or_else(PoisonError::into_inner);
    }

    fn reap(&self) {
        // Lock BEFORE waitpid: the REPL holds this lock while spawning,
        // so a child can never be reaped before it is in the table
        let mut jobs = self.lock();
        let flags = WaitPidFlag::WNOHANG | WaitPidFlag::WUNTRACED | WaitPidFlag::WCONTINUED;

        loop {
            match waitpid(None, Some(flags)) {
                Ok(WaitStatus::StillAlive) | Err(Errno::ECHILD) => break,
                Ok(status) => jobs.update(status),
                Err(Errno::EINTR) => {}
                Err(e) => {
                    warn!("waitpid: {e}");
                    break;
                }
            }
        }
        self.changed.notify_all();
    }

    fn handle_signal(&self, signals: SigSet) {
        loop {
            match signals.wait() {
                Ok(Signal::SIGCHLD) => self.reap(),
                // Forward Ctrl-C / Ctrl-Z to the whole foreground group
                Ok(signal @ (Signal::SIGINT | Signal::SIGTSTP)) => {
                    let jobs = self.lock();
                    if let Some(pgid) = jobs.foreground()
                        && let Err(e) = killpg(pgid, signal)
                    {
                        warn!("killpg: {e}");
                    }
                }
                Ok(Signal::SIGQUIT) => {
                    say!("Terminating after receipt of SIGQUIT signal");
                    process::exit(1);
                }
                Ok(_) => {}
                Err(e) => warn!("sigwait: {e}"),
            }
        }
    }
}

// ============================================================
// Parsing
// ============================================================

#[derive(Debug, PartialEq, Eq)]
struct CommandLine {
    argv: Vec<String>,
    background: bool,
}

/// Split on whitespace. Single quotes group characters into one argument.
fn parse(line: &str) -> CommandLine {
    let mut argv = Vec::new();
    let mut rest = line.trim_start();

    while !rest.is_empty() {
        let (arg, tail) = match rest.strip_prefix('\'') {
            Some(quoted) => quoted.split_once('\'').unwrap_or((quoted, "")),
            None => rest.split_at(rest.find(char::is_whitespace).unwrap_or(rest.len())),
        };
        argv.push(arg.to_owned());
        rest = tail.trim_start();
    }

    let background = argv.pop_if(|arg| arg == "&").is_some();
    CommandLine { argv, background }
}

/// Argument of `bg` / `fg`: either `%jid` or a PID.
#[derive(Debug, Clone, Copy)]
enum JobSpec {
    Jid(usize),
    Pid(Pid),
}

impl JobSpec {
    fn parse(arg: &str) -> Option<Self> {
        match arg.strip_prefix('%') {
            Some(jid) => jid.parse().ok().filter(|&n| n > 0).map(Self::Jid),
            None => arg
                .parse()
                .ok()
                .filter(|&n| n > 0)
                .map(|n| Self::Pid(Pid::from_raw(n))),
        }
    }
}

// ============================================================
// Shell
// ============================================================

struct Shell {
    shared: Arc<Shared>,
    // Signals the shell blocks and every child must unblock
    signals: SigSet,
    verbose: bool,
}

impl Shell {
    fn new(verbose: bool) -> nix::Result<Self> {
        let signals: SigSet = [
            Signal::SIGCHLD,
            Signal::SIGINT,
            Signal::SIGTSTP,
            Signal::SIGCONT,
        ]
        .into_iter()
        .collect();

        // Block before spawning the thread so that it inherits the mask
        signals.thread_block()?;

        let shared = Arc::new(Shared::default());
        let worker = Arc::clone(&shared);
        thread::spawn(move || worker.handle_signal(signals));

        Ok(Self {
            shared,
            signals,
            verbose,
        })
    }

    fn eval(&self, line: &str) {
        let CommandLine { argv, background } = parse(line);
        let Some((name, args)) = argv.split_first() else {
            return;
        };

        match name.as_str() {
            "quit" => process::exit(0),
            "jobs" => self.list_jobs(),
            "bg" => self.resume(name, args, State::Background),
            "fg" => self.resume(name, args, State::Foreground),
            _ => self.launch(name, args, background, line.trim()),
        }
    }

    fn launch(&self, name: &str, args: &[String], background: bool, cmdline: &str) {
        let signals = self.signals;
        let mut command = Command::new(name);
        command.args(args).process_group(0);
        // SAFETY: the closure runs between fork and exec and only
        // calls pthread_sigmask, which is async-signal-safe
        unsafe {
            command.pre_exec(move || signals.thread_unblock().map_err(io::Error::from));
        }

        // Held across spawn: see `Shared::reap`
        let mut jobs = self.shared.lock();
        let pid = match command.spawn() {
            // Dropping `Child` neither kills nor waits, `reap` does the waiting
            Ok(child) => Pid::from_raw(child.id().cast_signed()),
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return say!("{name}: command not found");
            }
            Err(e) => return say!("{name}: {e}"),
        };

        let state = if background {
            State::Background
        } else {
            State::Foreground
        };
        let jid = jobs.add(pid, state, cmdline);
        if self.verbose {
            say!("Added job: [{jid}] {pid} {cmdline}");
        }

        if background {
            say!("[{jid}] ({pid}) {cmdline}");
        } else {
            self.shared.wait_foreground(jobs);
        }
    }

    fn resume(&self, name: &str, args: &[String], state: State) {
        let [arg] = args else {
            return say!("{name} command requires PID or %jobid argument");
        };
        let Some(spec) = JobSpec::parse(arg) else {
            return say!("{name}: argument must be a PID or %jobid");
        };

        let mut jobs = self.shared.lock();
        let jid = match spec {
            JobSpec::Jid(jid) => Some(jid),
            JobSpec::Pid(pid) => jobs.jid_of(pid),
        };
        let Some((jid, job)) = jid.and_then(|jid| Some((jid, jobs.0.get_mut(&jid)?))) else {
            return match spec {
                JobSpec::Jid(jid) => say!("%{jid}: No such job"),
                JobSpec::Pid(pid) => say!("({pid}): No such process"),
            };
        };

        if let Err(e) = killpg(job.pid, Signal::SIGCONT) {
            return say!("killpg: {e}");
        }
        job.state = state;

        if state == State::Foreground {
            self.shared.wait_foreground(jobs);
        } else {
            say!("[{jid}] ({}) {}", job.pid, job.cmdline);
        }
    }

    fn list_jobs(&self) {
        for (
            jid,
            Job {
                pid,
                state,
                cmdline,
            },
        ) in &self.shared.lock().0
        {
            say!("[{jid}] ({pid}) {state} {cmdline}");
        }
    }

    fn run(&self, prompt: bool) -> io::Result<()> {
        let mut line = String::new();
        loop {
            if prompt {
                let _ = write!(io::stdout(), "tsh> ");
            }
            let _ = io::stdout().flush();
            line.clear();

            if io::stdin().read_line(&mut line)? == 0 {
                return Ok(()); // EOF (Ctrl-D)
            }
            self.eval(&line);
        }
    }
}

fn usage() -> ! {
    say!("Usage: tsh [-hvp]");
    say!("  -h  print this message");
    say!("  -v  print additional diagnostic information");
    say!("  -p  do not emit a command prompt");
    process::exit(1);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (mut verbose, mut prompt) = (false, true);
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-v" => verbose = true,
            "-p" => prompt = false,
            _ => usage(),
        }
    }

    Shell::new(verbose)?.run(prompt)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(line: &str, argv: &[&str], background: bool) {
        let parsed = parse(line);
        assert_eq!(parsed.argv, argv);
        assert_eq!(parsed.background, background);
    }

    #[test]
    fn parses_lines() {
        check("   ", &[], false);
        check("echo ''", &["echo", ""], false);
        check(
            "echo 'hello world' 'rust'\n",
            &["echo", "hello world", "rust"],
            false,
        );
        check("sleep 10 &\n", &["sleep", "10"], true);
    }
}
