/// Split an address into (tag, set index, block offset).
/// s = number of set index bits, b = number of block offset bits.
fn split_address(addr: u64, s: u32, b: u32) -> (u64, u64, u64) {
    let offset = addr & ((1 << b) - 1);
    let set = (addr >> b) & ((1 << s) - 1);
    let tag = addr >> (s + b);
    (tag, set, offset)
}

/// Same thing, but derive s and b from S and B with std helpers.
fn split_address_std(addr: u64, num_sets: u64, block_size: u64) -> (u64, u64, u64) {
    assert!(num_sets.is_power_of_two() && block_size.is_power_of_two());
    let (s, b) = (num_sets.ilog2(), block_size.ilog2());
    (addr >> (s + b), (addr >> b) % num_sets, addr % block_size)
}

struct DirectMapped {
    lines: Vec<Option<u64>>,
    s: u32,
    b: u32,
    hits: u32,
    misses: u32,
}

impl DirectMapped {
    fn new(s: u32, b: u32) -> Self {
        Self {
            lines: vec![None; 1 << s],
            s,
            b,
            hits: 0,
            misses: 0,
        }
    }

    /// return true on hit
    fn access(&mut self, addr: u64) -> bool {
        let (tag, set, _) = split_address(addr, self.s, self.b);
        let line = &mut self.lines[set as usize];
        if let Some(t) = line
            && *t == tag
        {
            self.hits += 1;
            return true;
        }
        *line = Some(tag);
        self.misses += 1;
        false
    }

    fn access_std(&mut self, addr: u64) -> bool {
        let (tag, set, _) = split_address(addr, self.s, self.b);
        // replace return the old value. So hit check and fill are one step.
        let hit = self.lines[set as usize].replace(tag) == Some(tag);
        if hit { self.hits += 1 } else { self.misses += 1 }
        hit
    }
}

fn main() {
    // S = 4 sets, B = 16 bytes. 0x00 and 0x40 map to the same set.
    let mut cache = DirectMapped::new(2, 4);
    for addr in [0x00, 0x40, 0x00, 0x40] {
        println!("{addr:#04x} -> hit = {}", cache.access(addr));
    }
    // All 4 accesses miss: this is thrashing caused by conflict misses.
    println!("hits = {}, misses = {}", cache.hits, cache.misses);
}
