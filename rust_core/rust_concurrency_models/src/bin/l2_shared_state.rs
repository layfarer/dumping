//! Lesson 2: shared memory with `Mutex` and `Condvar` (a bounded queue).

use std::{
    collections::VecDeque,
    sync::{Condvar, Mutex},
    thread,
};

struct BoundedQueue<T> {
    items: Mutex<VecDeque<T>>,
    capacity: usize,
    not_full: Condvar,
    not_empty: Condvar,
}

impl<T> BoundedQueue<T> {
    fn new(capacity: usize) -> Self {
        Self {
            items: Mutex::new(VecDeque::with_capacity(capacity)),
            capacity,
            not_full: Condvar::new(),
            not_empty: Condvar::new(),
        }
    }

    fn push(&self, item: T) {
        // `wait_while` releases the lock while sleeping and handles spurious wakeups
        let mut items = self
            .not_full
            .wait_while(self.items.lock().unwrap(), |q| q.len() == self.capacity)
            .unwrap();
        items.push_back(item);
        self.not_empty.notify_one();
    }

    fn pop(&self) -> T {
        let mut items = self
            .not_empty
            .wait_while(self.items.lock().unwrap(), |q| q.is_empty())
            .unwrap();
        let item = items.pop_front().expect("queue is not empty");
        self.not_full.notify_one();
        item
    }
}

fn main() {
    let queue = BoundedQueue::new(2);
    thread::scope(|s| {
        s.spawn(|| {
            for i in 1..=5 {
                queue.push(Some(i));
                println!("produced {i}");
            }
            queue.push(None); // end marker
        });
        s.spawn(|| {
            while let Some(i) = queue.pop() {
                println!("          consumed {i}");
            }
        });
    });
}
