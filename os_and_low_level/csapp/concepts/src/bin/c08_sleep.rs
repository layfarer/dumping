use std::ffi::c_int;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::{io, mem, ptr, thread};

static FIRED: AtomicBool = AtomicBool::new(false);

/// Signal handlers may only do async-signal-safe work (no println!, no allocation).
extern "C" fn on_alarm(_: c_int) {
    FIRED.store(true, Ordering::SeqCst);
}

fn cvt(ret: c_int) -> io::Result<()> {
    if ret == -1 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Sleeps using SIGALRM. Intended for a single-threaded program.
fn sleep_secs(secs: u32) -> io::Result<()> {
    if secs == 0 {
        return Ok(()); // alarm(0) cancels the timer, so we would sleep forever
    }
    FIRED.store(false, Ordering::SeqCst);

    // SAFETY: all structs are initialized before use and all pointers are valid.
    unsafe {
        // 1. Block SIGALRM so it cannot arrive before we are ready.
        let mut block: libc::sigset_t = mem::zeroed();
        let mut old_mask: libc::sigset_t = mem::zeroed();
        cvt(libc::sigemptyset(&mut block))?;
        cvt(libc::sigaddset(&mut block, libc::SIGALRM))?;
        cvt(libc::sigprocmask(libc::SIG_BLOCK, &block, &mut old_mask))?;

        // 2. Install the handler.
        let mut action: libc::sigaction = mem::zeroed();
        let mut old_action: libc::sigaction = mem::zeroed();
        action.sa_sigaction = on_alarm as *const () as libc::sighandler_t;
        cvt(libc::sigemptyset(&mut action.sa_mask))?;
        cvt(libc::sigaction(libc::SIGALRM, &action, &mut old_action))?;

        // 3. Arm the timer.
        libc::alarm(secs);

        // 4. Atomically unblock SIGALRM and wait for it.
        let mut wait_mask = old_mask;
        cvt(libc::sigdelset(&mut wait_mask, libc::SIGALRM))?;
        while !FIRED.load(Ordering::SeqCst) {
            libc::sigsuspend(&wait_mask); // always returns -1 with EINTR
        }

        // 5. Restore the previous state.
        cvt(libc::sigaction(libc::SIGALRM, &old_action, ptr::null_mut()))?;
        cvt(libc::sigprocmask(
            libc::SIG_SETMASK,
            &old_mask,
            ptr::null_mut(),
        ))?;
    }
    Ok(())
}

/// Same behavior using the std abstraction.
fn sleep_secs_std(secs: u32) {
    thread::sleep(Duration::from_secs(secs.into()));
}

fn main() -> io::Result<()> {
    println!("sleeping with signals...");
    sleep_secs(2)?;
    println!("sleeping with std...");
    sleep_secs_std(2);
    println!("done");
    Ok(())
}
