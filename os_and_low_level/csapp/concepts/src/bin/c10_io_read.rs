use std::fs::{self, File};
use std::io::{self, Read};

/// Read until `buf` is full or EOF. Handles short counts and EINTR manually, just like rio_readn.
fn read_full(f: &mut File, buf: &mut [u8]) -> io::Result<usize> {
    let mut total = 0;
    while total < buf.len() {
        match f.read(&mut buf[total..]) {
            Ok(0) => break, // EOF
            Ok(n) => total += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue, // EINTR
            Err(e) => return Err(e),
        }
    }
    Ok(total)
}

/// `take` caps the length and `read_to_end` loops internally until EOF or the cap.
fn read_full_std(f: &mut File, n: usize) -> io::Result<Vec<u8>> {
    let mut out = Vec::with_capacity(n);
    f.take(n as u64).read_to_end(&mut out)?;
    Ok(out)
}

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join("csapp_ch10_a.txt");
    fs::write(&path, "hello, csapp")?;

    let mut buf = [0u8; 64]; // bigger than the file, so we get a short count
    let n = read_full(&mut File::open(&path)?, &mut buf)?;
    println!(
        "read_full     : {n} bytes = {:?}",
        std::str::from_utf8(&buf[..n])
    );

    let v = read_full_std(&mut File::open(&path)?, 64)?;
    println!("read_full_std : {} bytes", v.len());
    Ok(())
}
