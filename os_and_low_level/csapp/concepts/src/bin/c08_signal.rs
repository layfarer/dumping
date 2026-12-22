use std::mem::zeroed;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

static GOT_SIGINT: AtomicBool = AtomicBool::new(false);

// Only async-signal-safe work here: no println!, no allocation.
extern "C" fn on_sigint(_sig: libc::c_int) {
    GOT_SIGINT.store(true, Ordering::Relaxed);
}

// Reap all terminated children, because pending signals are not queued.
// A real handler should also save and restore errno.
extern "C" fn on_sigchld(_sig: libc::c_int) {
    while unsafe { libc::waitpid(-1, null_mut(), libc::WNOHANG) } > 0 {}
}

fn install(sig: libc::c_int, handler: extern "C" fn(libc::c_int)) {
    unsafe {
        let mut sa: libc::sigaction = zeroed();
        sa.sa_sigaction = handler as usize;
        libc::sigemptyset(&mut sa.sa_mask);
        sa.sa_flags = libc::SA_RESTART;
        assert_eq!(libc::sigaction(sig, &sa, null_mut()), 0);
    }
}

fn main() {
    install(libc::SIGINT, on_sigint);
    install(libc::SIGCHLD, on_sigchld);

    unsafe {
        let mut mask: libc::sigset_t = zeroed();
        let mut prev: libc::sigset_t = zeroed();
        libc::sigemptyset(&mut mask);
        libc::sigaddset(&mut mask, libc::SIGINT);

        // Block SIGINT so it cannot sneak in between the flag check and the sleep.
        libc::sigprocmask(libc::SIG_BLOCK, &mask, &mut prev);
        println!("pid {}: press Ctrl+C", std::process::id());
        while !GOT_SIGINT.load(Ordering::Relaxed) {
            libc::sigsuspend(&prev); // atomically unblock + pause
        }
        libc::sigprocmask(libc::SIG_SETMASK, &prev, null_mut());
    }
    println!("got SIGINT, exiting");
}
