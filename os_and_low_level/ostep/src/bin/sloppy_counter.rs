use std::sync::Mutex;
use std::thread;
use std::time::Instant;

struct Sloppy {
    global: Mutex<u64>,
    threshold: u64,
}

struct LocalCounter<'a> {
    owner: &'a Sloppy,
    local: u64,
}

impl Sloppy {
    fn local(&self) -> LocalCounter<'_> {
        LocalCounter {
            owner: self,
            local: 0,
        }
    }
    fn get(&self) -> u64 {
        *self.global.lock().unwrap() // may lag behind the true value
    }
}

impl LocalCounter<'_> {
    fn inc(&mut self) {
        self.local += 1;
        if self.local >= self.owner.threshold {
            self.flush();
        }
    }
    fn flush(&mut self) {
        *self.owner.global.lock().unwrap() += self.local;
        self.local = 0;
    }
}

impl Drop for LocalCounter<'_> {
    fn drop(&mut self) {
        self.flush(); // never lose the leftover count
    }
}

fn main() {
    const THREADS: usize = 4;
    const ITERS: u64 = 1_000_000;

    // Precise counter: every increment takes the lock.
    let precise = Mutex::new(0u64);
    let t = Instant::now();
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| (0..ITERS).for_each(|_| *precise.lock().unwrap() += 1));
        }
    });
    println!("precise: {} in {:?}", precise.lock().unwrap(), t.elapsed());

    // Sloppy counter: the lock is taken once per `threshold` increments.
    let sloppy = Sloppy {
        global: Mutex::new(0),
        threshold: 1024,
    };
    let t = Instant::now();
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                let mut c = sloppy.local();
                (0..ITERS).for_each(|_| c.inc());
            }); // drop flushes the remainder
        }
    });
    println!("sloppy : {} in {:?}", sloppy.get(), t.elapsed());
}
