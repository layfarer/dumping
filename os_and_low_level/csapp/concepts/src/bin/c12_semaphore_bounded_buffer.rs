use std::collections::VecDeque;
use std::sync::mpsc::sync_channel;
use std::sync::{Condvar, Mutex};
use std::thread;

struct Semaphore {
    count: Mutex<usize>,
    cv: Condvar,
}

impl Semaphore {
    fn new(n: usize) -> Self {
        Self {
            count: Mutex::new(n),
            cv: Condvar::new(),
        }
    }

    /// P: wait until count > 0, then decrement.
    fn p(&self) {
        let mut c = self.count.lock().unwrap();
        while *c == 0 {
            c = self.cv.wait(c).unwrap(); // atomically unlock + sleep, relock on wake
        }
        *c -= 1;
    }

    /// Same as `p`, using wait_while to hide the loop.
    #[allow(dead_code)]
    fn p_std(&self) {
        let mut c = self
            .cv
            .wait_while(self.count.lock().unwrap(), |c| *c == 0)
            .unwrap();
        *c -= 1;
    }

    /// V: increment and wake one waiter.
    fn v(&self) {
        *self.count.lock().unwrap() += 1;
        self.cv.notify_one();
    }
}

/// Bounded buffer from the textbook (sbuf).
struct Sbuf {
    buf: Mutex<VecDeque<u32>>, // protects the queue itself
    slots: Semaphore,          // number of free slots
    items: Semaphore,          // number of available items
}

impl Sbuf {
    fn new(cap: usize) -> Self {
        Self {
            buf: Mutex::new(VecDeque::new()),
            slots: Semaphore::new(cap),
            items: Semaphore::new(0),
        }
    }
    fn insert(&self, x: u32) {
        self.slots.p();
        self.buf.lock().unwrap().push_back(x);
        self.items.v();
    }
    fn remove(&self) -> u32 {
        self.items.p();
        let x = self.buf.lock().unwrap().pop_front().unwrap();
        self.slots.v();
        x
    }
}

fn main() {
    const N: u32 = 20;

    // Manual version
    let sbuf = Sbuf::new(4);
    let sum = thread::scope(|s| {
        s.spawn(|| (0..N).for_each(|i| sbuf.insert(i)));
        s.spawn(|| (0..N).map(|_| sbuf.remove()).sum::<u32>())
            .join()
            .unwrap()
    });
    println!("sbuf sum = {sum}");

    // _std: sync_channel is a bounded buffer. send blocks when full, recv blocks when empty.
    let (tx, rx) = sync_channel::<u32>(4);
    let producer = thread::spawn(move || (0..N).for_each(|i| tx.send(i).unwrap()));
    let sum_std: u32 = rx.iter().sum(); // the loop ends when tx is dropped
    producer.join().unwrap();
    println!("channel sum = {sum_std}");
}
