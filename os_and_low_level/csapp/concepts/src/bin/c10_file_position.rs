use std::fs::{self, File};
use std::io::{self, Read};

fn next_byte(f: &mut File) -> io::Result<char> {
    let mut b = [0u8; 1];
    f.read_exact(&mut b)?;
    Ok(b[0] as char)
}

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join("csapp_ch10_b.txt");
    fs::write(&path, "abcdef")?;

    // Two open calls: two file table entries, so two independent offsets.
    let mut a = File::open(&path)?;
    let mut b = File::open(&path)?;
    println!("a reads {}", next_byte(&mut a)?); // 'a'
    println!("b reads {}", next_byte(&mut b)?); // 'a' again

    // try_clone is dup: same file table entry, so the offset is shared.
    let mut c = a.try_clone()?;
    println!("c reads {}", next_byte(&mut c)?); // 'b'
    println!("a reads {}", next_byte(&mut a)?); // 'c', because c advanced the shared offset
    Ok(())
}
