use std::fs::{self, File};
use std::io;
use std::os::fd::AsRawFd;
use std::process::{Command, Stdio};

fn redirect_with_dup2(path: &std::path::Path) -> io::Result<()> {
    let file = File::create(path)?;
    unsafe {
        let saved = libc::dup(libc::STDOUT_FILENO); // keep the original stdout
        libc::dup2(file.as_raw_fd(), libc::STDOUT_FILENO); // fd 1 now points to the file
        println!("this line goes to the file"); // line-buffered, flushed at '\n'
        libc::dup2(saved, libc::STDOUT_FILENO); // restore
        libc::close(saved);
    }
    Ok(())
}

/// What a shell does for `cmd > file`: the child's fd 1 is wired to the file before execve.
fn redirect_std(path: &std::path::Path) -> io::Result<()> {
    let file = File::create(path)?;
    Command::new("echo")
        .arg("this line also goes to a file")
        .stdout(Stdio::from(file))
        .status()?;
    Ok(())
}

fn main() -> io::Result<()> {
    let p1 = std::env::temp_dir().join("csapp_ch10_dup2.txt");
    let p2 = std::env::temp_dir().join("csapp_ch10_cmd.txt");
    redirect_with_dup2(&p1)?;
    redirect_std(&p2)?;
    print!("{}{}", fs::read_to_string(p1)?, fs::read_to_string(p2)?);
    Ok(())
}
