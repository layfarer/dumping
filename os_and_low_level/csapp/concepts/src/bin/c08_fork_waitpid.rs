use libc::{_exit, WEXITSTATUS, WIFEXITED, fork, waitpid};
use std::process::Command;

fn run_child() {
    let pid = unsafe { fork() };
    match pid {
        -1 => panic!("fork failed: {}", std::io::Error::last_os_error()),
        0 => {
            // Child: has a copy of the parent's address space and a different PID.
            println!("child pid = {}", std::process::id());
            unsafe { _exit(42) } // use _exit in a forked child, not exit
        }
        child => {
            // Parent: reap the child, otherwise it stays a zombie.
            let mut status = 0;
            let r = unsafe { waitpid(child, &mut status, 0) };
            assert_eq!(r, child);
            if WIFEXITED(status) {
                println!("parent: child {child} exited with {}", WEXITSTATUS(status));
            }
        }
    }
}

/// std::process::Command does fork + execve + waitpid.
fn run_child_std() -> std::io::Result<()> {
    let status = Command::new("sh").args(["-c", "exit 42"]).spawn()?.wait()?;
    println!("std: exit code = {:?}", status.code());
    Ok(())
}

fn main() -> std::io::Result<()> {
    run_child();
    run_child_std()
}
