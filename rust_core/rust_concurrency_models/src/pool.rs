//! A small work-stealing thread pool.

use std::{
    collections::VecDeque,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread::{self, JoinHandle},
};

type Job = Box<dyn FnOnce() + Send + 'static>;

#[derive(Default)]
struct State {
    /// Jobs pushed but not yet claimed by a worker.
    queued: usize,
    closed: bool,
}

struct Shared {
    /// One deque per worker.
    locals: Vec<Mutex<VecDeque<Job>>>,
    state: Mutex<State>,
    available: Condvar,
    next: AtomicUsize,
}

impl Shared {
    /// Pops from the back of our own deque, otherwise steals from the front of another.
    fn take(&self, me: usize) -> Option<Job> {
        if let Some(job) = self.locals[me].lock().unwrap().pop_back() {
            return Some(job);
        }
        let n = self.locals.len();
        (1..n).find_map(|offset| self.locals[(me + offset) % n].lock().unwrap().pop_front())
    }

    fn work(&self, me: usize) {
        loop {
            {
                let mut state = self
                    .available
                    .wait_while(self.state.lock().unwrap(), |s| s.queued == 0 && !s.closed)
                    .unwrap();
                if state.queued == 0 {
                    return; // closed and drained
                }
                state.queued -= 1; // claim one job
            }
            // A claimed job exists somewhere, but one scan can miss it
            let job = loop {
                if let Some(job) = self.take(me) {
                    break job;
                }
                thread::yield_now();
            };
            // A panicking job must not kill the worker
            let _ = catch_unwind(AssertUnwindSafe(job));
        }
    }
}

pub struct ThreadPool {
    shared: Arc<Shared>,
    workers: Vec<JoinHandle<()>>,
}

impl ThreadPool {
    pub fn new(size: usize) -> Self {
        assert!(size > 0, "pool needs at least one worker");
        let shared = Arc::new(Shared {
            locals: (0..size).map(|_| Mutex::default()).collect(),
            state: Mutex::default(),
            available: Condvar::new(),
            next: AtomicUsize::new(0),
        });
        let workers = (0..size)
            .map(|me| {
                let shared = Arc::clone(&shared);
                thread::spawn(move || shared.work(me))
            })
            .collect();
        Self { shared, workers }
    }

    pub fn execute(&self, job: impl FnOnce() + Send + 'static) {
        let shared = &self.shared;
        let target = shared.next.fetch_add(1, Ordering::Relaxed) % shared.locals.len();
        shared.locals[target]
            .lock()
            .unwrap()
            .push_back(Box::new(job));
        shared.state.lock().unwrap().queued += 1;
        shared.available.notify_one();
    }
}

/// Graceful shutdown: finish every queued job, then join the workers.
impl Drop for ThreadPool {
    fn drop(&mut self) {
        self.shared.state.lock().unwrap().closed = true;
        self.shared.available.notify_all();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}
