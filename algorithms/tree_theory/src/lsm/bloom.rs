/// Bloom filter dùng double hashing trên FNV-1a.
pub(super) struct Bloom {
    bits: Vec<u64>,
    hashes: u32,
}

fn fnv1a(data: &[u8], seed: u64) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325 ^ seed, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl Bloom {
    /// Chọn `m` và `k` theo số key và tỉ lệ false positive mong muốn.
    pub fn new(keys: usize, false_positive_rate: f64) -> Self {
        let n = keys.max(1) as f64;
        let ln2 = std::f64::consts::LN_2;
        let m = (-n * false_positive_rate.ln() / (ln2 * ln2))
            .ceil()
            .max(64.0);
        let k = (m / n * ln2).round().clamp(1.0, 30.0);
        Self {
            bits: vec![0; (m as usize).div_ceil(64)],
            hashes: k as u32,
        }
    }

    fn positions(&self, key: &[u8]) -> impl Iterator<Item = usize> + use<> {
        let first = fnv1a(key, 0);
        let second = fnv1a(key, 0x9e37_79b9_7f4a_7c15) | 1;
        let m = self.bits.len() as u64 * 64;
        (0..self.hashes)
            .map(move |i| (first.wrapping_add(second.wrapping_mul(u64::from(i))) % m) as usize)
    }

    pub fn add(&mut self, key: &[u8]) {
        for p in self.positions(key) {
            self.bits[p / 64] |= 1 << (p % 64);
        }
    }

    pub fn may_contain(&self, key: &[u8]) -> bool {
        self.positions(key)
            .all(|p| self.bits[p / 64] & (1 << (p % 64)) != 0)
    }
}
