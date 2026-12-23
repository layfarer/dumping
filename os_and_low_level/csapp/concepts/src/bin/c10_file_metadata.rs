use std::os::unix::fs::MetadataExt;
use std::{fs, io};

/// Manual S_ISREG / S_ISDIR style check on the mode bits.
fn file_kind(mode: u32) -> &'static str {
    match mode & 0o170000 {
        0o100000 => "regular file",
        0o040000 => "directory",
        0o120000 => "symlink",
        0o140000 => "socket",
        0o020000 => "character device",
        _ => "other",
    }
}

fn file_kind_std(m: &fs::Metadata) -> &'static str {
    let t = m.file_type();
    if t.is_file() {
        "regular file"
    } else if t.is_dir() {
        "directory"
    } else if t.is_symlink() {
        "symlink"
    } else {
        "other"
    }
}

fn main() -> io::Result<()> {
    for p in ["/etc/hosts", "/tmp", "/dev/null"] {
        let m = fs::metadata(p)?;
        println!(
            "{p:12} {:16} std={:12} size={} perm={:o}",
            file_kind(m.mode()),
            file_kind_std(&m),
            m.size(),
            m.mode() & 0o777
        );
    }
    Ok(())
}
