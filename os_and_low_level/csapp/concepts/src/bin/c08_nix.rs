use std::ffi::c_int;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use nix::errno::Errno;
use nix::sys::signal::{
    SaFlags, SigAction, SigHandler, SigSet, SigmaskHow, Signal, kill, sigaction, sigprocmask,
};
use nix::sys::wait::{WaitStatus, waitpid};
use nix::unistd::{ForkResult, alarm, dup2_stdout, execve, fork, getpid, pause, pipe, read, write};

static GOT_ALARM: AtomicBool = AtomicBool::new(false);

extern "C" fn on_alarm(_sig: c_int) {
    GOT_ALARM.store(true, Ordering::Relaxed);
}

/// pipe + fork + dup2 + execve + read + waitpid
fn demo_exec() -> nix::Result<()> {
    let (reader, writer) = pipe()?;

    match unsafe { fork() }? {
        ForkResult::Child => {
            drop(reader);
            if dup2_stdout(&writer).is_ok() {
                drop(writer);
                let argv = [c"sh", c"-c", c"echo hello from $NAME"];
                let envp = [c"NAME=execve"];
                let _ = execve(c"/bin/sh", &argv, &envp);
            }
            unsafe { nix::libc::_exit(127) }
        }
        ForkResult::Parent { child } => {
            drop(writer);
            let mut out = Vec::new();
            let mut buf = [0u8; 64];
            loop {
                match read(&reader, &mut buf) {
                    Ok(0) => break,
                    Ok(n) => out.extend_from_slice(&buf[..n]),
                    Err(Errno::EINTR) => continue,
                    Err(e) => return Err(e),
                }
            }
            print!("[exec] {}", String::from_utf8_lossy(&out));
            println!("[exec] {:?}", waitpid(child, None)?);
        }
    }
    Ok(())
}

/// Command does pipe + fork + execve + waitpid.
fn demo_exec_std() -> io::Result<()> {
    let output = Command::new("/bin/sh")
        .args(["-c", "echo hello from $NAME"])
        .env_clear()
        .env("NAME", "Command")
        .stderr(Stdio::inherit())
        .output()?;
    print!("[exec_std] {}", String::from_utf8_lossy(&output.stdout));
    println!("[exec_std] {}", output.status);
    Ok(())
}

/// fork + kill + waitpid: the parent terminates a sleeping child.
fn demo_kill() -> nix::Result<()> {
    match unsafe { fork() }? {
        ForkResult::Child => loop {
            pause();
        },
        ForkResult::Parent { child } => {
            kill(child, Signal::SIGTERM)?;
            match waitpid(child, None)? {
                WaitStatus::Signaled(pid, sig, _) => println!("[kill] {pid} killed by {sig}"),
                other => println!("[kill] unexpected: {other:?}"),
            }
        }
    }
    Ok(())
}

/// Child::kill always sends SIGKILL.
fn demo_kill_std() -> io::Result<()> {
    let mut child = Command::new("sleep").arg("10").spawn()?;
    child.kill()?;
    println!("[kill_std] killed by signaled {:?}", child.wait()?.signal());
    Ok(())
}

/// sigaction + sigprocmask + alarm + sigsuspend.
/// A hardware timer interrupt enters the kernel, user space only sees SIGALRM.
fn demo_alarm() -> nix::Result<()> {
    let action = SigAction::new(
        SigHandler::Handler(on_alarm),
        SaFlags::SA_RESTART,
        SigSet::empty(),
    );
    unsafe { sigaction(Signal::SIGALRM, &action) }?;
}

fn main() {}
