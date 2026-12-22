use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Bug: another process can create the file between the check and the write.
fn create_config_racy(path: &Path, data: &[u8]) -> io::Result<()> {
    if !path.exists() {          // time of check
        fs::write(path, data)?;  // time of use
    }
    Ok(())
}

/// Bug: check and create happen in one atomic syscall (O_CREAT | O_EXCL on Unix).
fn create_config(path: &Path, data: &[u8]) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create_new(true) // fails with AlreadyExists if the path exists
        .open(path)?
        .write_all(data)
}

/// Same fix using the std shorthand.
fn create_config_std(path: &Path, data: &[u8]) -> io::Result<()> {
    File::create_new(path)?.write_all(data)
}

fn main() {}
