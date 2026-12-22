use std::{fs::File, io::Read};

#[derive(Debug)]
struct ElfInfo {
    is_64bit: bool,
    little_endian: bool,
    elf_type: u16, // 1 = ET_REL, 2 = ET_EXEC, 3 = ET_DYN (shared object or PIE)
    machine: u16,  // 0x3e = x86-64, oxb8 = AArch64
    entry: u64,
}

/// Manual byte shifting. Assume a 64-bit little-endian ELF.
fn parse_elf_header(buf: &[u8; 64]) -> Option<ElfInfo> {
    if buf[0] != 0x7f || buf[1] != b'E' || buf[2] != b'L' || buf[3] != b'F' {
        return None;
    }
    let u16_at = |i: usize| u16::from(buf[i]) | (u16::from(buf[i + 1]) << 8);
    let mut entry = 0u64;
    for i in 0..8 {
        entry |= u64::from(buf[24 + i]) << (8 * i);
    }
    Some(ElfInfo {
        is_64bit: buf[4] == 2,
        little_endian: buf[5] == 1,
        elf_type: u16_at(16),
        machine: u16_at(18),
        entry,
    })
}

fn parse_elf_header_std(buf: &[u8; 64]) -> Option<ElfInfo> {
    if !buf.starts_with(b"\x7fELF") {
        return None;
    }
    Some(ElfInfo {
        is_64bit: buf[4] == 2,
        little_endian: buf[5] == 1,
        elf_type: u16::from_le_bytes(buf[16..18].try_into().ok()?),
        machine: u16::from_le_bytes(buf[18..20].try_into().ok()?),
        entry: u64::from_le_bytes(buf[24..32].try_into().ok()?),
    })
}

fn main() -> std::io::Result<()> {
    let mut buf = [0u8; 64];
    // On Linux this is the ELF of the running binary itself.
    File::open("/proc/self/exe")?.read_exact(&mut buf)?;
    println!("{:?}", parse_elf_header(&buf));
    println!("{:?}", parse_elf_header_std(&buf));
    Ok(())
}
