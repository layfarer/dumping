//! Ch8 - Unreliable clocks: wall-clock time cannot order events across machines.
//!
//! Last-write-wins (LWW) using timestamps from skewed clocks silently drops a write
//! that happened LATER. A logical (Lamport) clock orders events by causality instead.

#[derive(Clone, Copy, Debug)]
struct Write {
    value: i32,
    timestamp: u64,
}

/// LWW conflict resolution: the highest timestamp wins.
fn lww(a: Write, b: Write) -> Write {
    if a.timestamp >= b.timestamp { a } else { b }
}

#[derive(Default)]
struct Lamport {
    counter: u64,
}

impl Lamport {
    /// A local event (e.g. a write)
    fn tick(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    /// We saw something with the remote timestamp: move past it, so our next event is "after"
    fn observe(&mut self, remote: u64) {
        self.counter = self.counter.max(remote);
    }
}

fn main() {
    println!(
        "Story: node A writes x=1. Node B READS x=1, then writes x=2 (so x=2 is causally later).\n"
    );

    println!("=== wall clocks, B's clock runs 200ms behind ===");
    // Real time: A writes at t=1000ms, B writes at t=1100ms. B's clock shows 900
    let a = Write {
        value: 1,
        timestamp: 1000,
    };
    let b = Write {
        value: 2,
        timestamp: 1100 - 200,
    };
    let winner = lww(a, b);
    println!("  A: {a:?}\n  B: {b:?}");
    println!(
        "  LWW winner: x={}    <- B's later write was silently lost",
        winner.value
    );

    println!("\n=== Lamport clocks ===");
    let (mut clock_a, mut clock_b) = (Lamport::default(), Lamport::default());
    let a = Write {
        value: 1,
        timestamp: clock_a.tick(),
    };
    clock_b.observe(a.timestamp); // B read A's value, so B learns A's timestamp
    let b = Write {
        value: 2,
        timestamp: clock_b.tick(),
    };
    let winner = lww(a, b);
    println!("  A: {a:?}\n  B: {b:?}");
    println!(
        "  winner: x={}   <- causal order respected, whatever the wall clocks say",
        winner.value
    );
    println!("\nCaveat: Lamport clocks cannot tell 'concurrent' from 'causally ordered'.");
    println!("That is what version vectors are for (Ch5 leaderless replication).");
}
