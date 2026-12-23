use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;

/// Test-and-set spinlock. swap(true) atomically sets the flag and returns the old value.
struct SpinLock<T> {
    flag: AtomicBool,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for SpinLock<T> {}

struct SpinGuard<'a, T> {
    lock: &'a SpinLock<T>,
}

impl<T> SpinLock<T> {
    const fn new(v: T) -> Self {
        Self {
            flag: AtomicBool::new(false),
            data: UnsafeCell::new(v),
        }
    }

    fn lock(&self) -> SpinGuard<'_, T> {
        // Acquire pairs with the Release in unlock, so the critical section is ordered.
        while self.flag.swap(true, Ordering::Acquire) {
            std::hint::spin_loop(); // burn CPU, this is why spinlocks are bad on one core
        }
        SpinGuard { lock: self }
    }
}

impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.flag.store(false, Ordering::Release);
    }
}

/// Ticket lock: fetch-and-add hands out tickets, so threads are served in FIFO order (fair).
struct TicketLock {
    next: AtomicU64,
    serving: AtomicU64,
}

impl TicketLock {
    const fn new() -> Self {
        Self {
            next: AtomicU64::new(0),
            serving: AtomicU64::new(0),
        }
    }
    fn lock(&self) {
        let my = self.next.fetch_add(1, Ordering::Relaxed);
        while self.serving.load(Ordering::Acquire) != my {
            std::hint::spin_loop();
        }
    }
    fn unlock(&self) {
        self.serving.fetch_add(1, Ordering::Release);
    }
}

const THREADS: u64 = 4;
const ITERS: u64 = 100_000;

fn main() {
    // 1. SpinLock<T>
    let spin = SpinLock::new(0u64);
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| (0..ITERS).for_each(|_| *spin.lock() += 1));
        }
    });
    println!("spinlock = {}", *spin.lock());

    // 2. TicketLock protecting a deliberately non-atomic read-modify-write.
    let ticket = TicketLock::new();
    let counter = AtomicU64::new(0);
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                for _ in 0..ITERS {
                    ticket.lock();
                    let v = counter.load(Ordering::Relaxed); // load and store are separate steps,
                    counter.store(v + 1, Ordering::Relaxed); // so only the lock prevents lost updates
                    ticket.unlock();
                }
            });
        }
    });
    println!("ticket   = {}", counter.load(Ordering::Relaxed));

    // 3. std: Mutex sleeps instead of spinning (futex under the hood on Linux).
    let std_mutex = Mutex::new(0u64);
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| (0..ITERS).for_each(|_| *std_mutex.lock().unwrap() += 1));
        }
    });
    println!("std Mutex = {}", std_mutex.lock().unwrap());
    // All three must print THREADS * ITERS = 400000.
}
