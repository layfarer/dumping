use std::collections::VecDeque;

fn fifo(refs: &[u32], cap: usize) -> usize {
    let mut frames: VecDeque<u32> = VecDeque::new();
    let mut hits = 0;
    for &p in refs {
        if frames.contains(&p) {
            hits += 1;
            continue;
        }
        if frames.len() == cap {
            frames.pop_front(); // evict the oldest page
        }
        frames.push_back(p);
    }
    hits
}

fn lru(refs: &[u32], cap: usize) -> usize {
    let mut frames: Vec<u32> = Vec::new(); // front = least recently used
    let mut hits = 0;
    for &p in refs {
        if let Some(pos) = frames.iter().position(|&x| x == p) {
            hits += 1;
            frames.remove(pos); // move to the most recent end
        } else if frames.len() == cap {
            frames.remove(0);
        }
        frames.push(p);
    }
    hits
}

/// Clock: approximate LRU using a use bit and a hand sweeping around the frames.
fn clock(refs: &[u32], cap: usize) -> usize {
    let mut frames: Vec<(u32, bool)> = Vec::new(); // (page, use bit)
    let mut hand = 0;
    let mut hits = 0;
    for &p in refs {
        if let Some(f) = frames.iter_mut().find(|f| f.0 == p) {
            f.1 = true; // hardware would set this on every access
            hits += 1;
            continue;
        }
        if frames.len() < cap {
            frames.push((p, true));
            continue;
        }
        while frames[hand].1 {
            frames[hand].1 = false; // second chance
            hand = (hand + 1) % cap;
        }
        frames[hand] = (p, true);
        hand = (hand + 1) % cap;
    }
    hits
}

fn main() {
    let refs = [0, 1, 2, 0, 1, 3, 0, 3, 1, 2, 1];
    for (name, f) in [
        ("FIFO", fifo as fn(&[u32], usize) -> usize),
        ("LRU", lru),
        ("Clock", clock),
    ] {
        let hits = f(&refs, 3);
        println!(
            "{name:5} hits = {hits}/{} ({:.1}%)",
            refs.len(),
            100.0 * hits as f64 / refs.len() as f64
        );
    }
}
