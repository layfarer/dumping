/// RAID-4/5 parity: XOR of all data blocks.
fn parity(blocks: &[Vec<u8>]) -> Vec<u8> {
    let mut p = vec![0u8; blocks[0].len()];
    for b in blocks {
        for (pi, &bi) in p.iter_mut().zip(b) {
            *pi ^= bi;
        }
    }
    p
}

fn parity_std(blocks: &[Vec<u8>]) -> Vec<u8> {
    (0..blocks[0].len())
        .map(|i| blocks.iter().fold(0u8, |acc, b| acc ^ b[i]))
        .collect()
}

fn xor_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |a, &b| a ^ b)
}

fn additive_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |a, &b| a.wrapping_add(b))
}

/// Fletcher-16: the second sum depends on byte positions, so reordering is detected.
fn fletcher16(data: &[u8]) -> u16 {
    let (mut s1, mut s2) = (0u16, 0u16);
    for &b in data {
        s1 = (s1 + u16::from(b)) % 255;
        s2 = (s2 + s1) % 255;
    }
    (s2 << 8) | s1
}

fn main() {
    // RAID: lose disk 1, rebuild it from the survivors plus parity.
    let disks = vec![b"AAAA".to_vec(), b"BBBB".to_vec(), b"CCCC".to_vec()];
    let p = parity(&disks);
    assert_eq!(p, parity_std(&disks));

    let rebuilt = parity(&[disks[0].clone(), disks[2].clone(), p]);
    assert_eq!(rebuilt, disks[1]);
    println!("disk 1 rebuilt: {}", String::from_utf8_lossy(&rebuilt));

    // Checksums: swap two bytes, a classic corruption that weak checksums miss.
    let good = [1u8, 2, 3, 4];
    let bad = [2u8, 1, 3, 4];
    println!(
        "xor      same: {}",
        xor_checksum(&good) == xor_checksum(&bad)
    ); // true, missed
    println!(
        "additive same: {}",
        additive_checksum(&good) == additive_checksum(&bad)
    ); // true, missed
    println!("fletcher same: {}", fletcher16(&good) == fletcher16(&bad)); // false, detected
}
