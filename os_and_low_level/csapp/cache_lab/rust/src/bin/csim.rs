//! Cache (S, E, B, m):
//!     - S = 2^s sets
//!     - E lines/set
//!     - B = 2^b bytes/block
//!     - m bit address
//!     - Capacity C = S * E * B
//!
//! Address: tag | set index | block offset, t = m - s - b
//!     - s = number of set index bits
//!     - b = number of block offset bits

use std::{env, fs, process::ExitCode};

const USAGE: &str = "Usage: csim [-v] -s <s> -E <E> -b <b> -t <tracefile>";

struct Line {
    tag: u64,
    last_used: u64,
}

struct Cache {
    sets: Vec<Vec<Line>>,
    ways: usize,
    s: u32,
    b: u32,
    clock: u64,
    hits: u64,
    misses: u64,
    evictions: u64,
}

impl Cache {
    fn new(s: u32, ways: usize, b: u32) -> Self {
        Self {
            sets: (0..1usize << s).map(|_| Vec::with_capacity(ways)).collect(),
            ways,
            s,
            b,
            clock: 0,
            hits: 0,
            misses: 0,
            evictions: 0,
        }
    }

    fn access(&mut self, addr: u64) -> &'static str {
        self.clock += 1;
        let now = self.clock;
        let tag = addr >> (self.s + self.b);
        let set = &mut self.sets[((addr >> self.b) & ((1u64 << self.s) - 1)) as usize];

        if let Some(line) = set.iter_mut().find(|l| l.tag == tag) {
            line.last_used = now;
            self.hits += 1;
            return "hit";
        }

        self.misses += 1;
        let line = Line {
            tag,
            last_used: now,
        };
        if set.len() < self.ways {
            set.push(line);
            "miss"
        } else {
            let victim = set.iter_mut().min_by_key(|l| l.last_used).unwrap();
            *victim = line;
            self.evictions += 1;
            "miss eviction"
        }
    }
}

fn parse_line(line: &str) -> Option<(char, u64)> {
    let (op, rest) = line.strip_prefix(' ')?.split_once(' ')?;
    let (addr, _size) = rest.split_once(',')?;
    Some((op.chars().next()?, u64::from_str_radix(addr, 16).ok()?))
}

fn main() -> ExitCode {
    let (mut s, mut e, mut b, mut trace, mut verbose) = (None, None, None, None, false);
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "-v" => verbose = true,
            "-s" => s = args.next().and_then(|v| v.parse::<u32>().ok()),
            "-E" => e = args.next().and_then(|v| v.parse::<usize>().ok()),
            "-b" => b = args.next().and_then(|v| v.parse::<u32>().ok()),
            "-t" => trace = args.next(),
            _ => {}
        }
    }
    let (Some(s), Some(e), Some(b), Some(trace)) = (s, e, b, trace) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    if e == 0 || s + b >= 64 {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }

    let text = match fs::read_to_string(&trace) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{trace}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let mut cache = Cache::new(s, e, b);
    for line in text.lines() {
        let Some((op, addr)) = parse_line(line) else {
            continue;
        };

        let mut result = cache.access(addr).to_string();
        if op == 'M' {
            result += &format!(" {}", cache.access(addr));
        }
        if verbose {
            println!("{} {result}", line.trim_start());
        }
    }

    println!(
        "hits: {}, misses: {}, evictions: {}",
        cache.hits, cache.misses, cache.evictions
    );
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_mapped_conflict_evicts() {
        let mut c = Cache::new(4, 1, 4);
        assert_eq!(c.access(0x10), "miss");
        assert_eq!(c.access(0x10), "hit");
        assert_eq!(c.access(0x110), "miss eviction");
        assert_eq!((c.hits, c.misses, c.evictions), (1, 2, 1));
    }

    #[test]
    fn lru_evicts_oldest() {
        let mut c = Cache::new(0, 2, 4); // One set, two ways.
        c.access(0x00);
        c.access(0x10);
        c.access(0x00); // 0x10 is now LRU.
        assert_eq!(c.access(0x20), "miss eviction");
        assert_eq!(c.access(0x00), "hit");
        assert_eq!(c.access(0x10), "miss eviction");
    }
}
