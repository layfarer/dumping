//! Executor: owns tasks, keeps a ready queue, and polls whatever was woken.

use std::{
    collections::VecDeque,
    io,
    pin::{Pin, pin},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll, Wake, Waker},
};

use crate::reactor::Reactor;

type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send>>;
type ReadyQueue = Mutex<VecDeque<Arc<Task>>>;

/// A top-level future plus the data needed to reschedule it.
struct Task {
    /// `None` once the future has completed.
    future: Mutex<Option<BoxFuture>>,
    /// Prevents the same task from being queued twice.
    queued: AtomicBool,
    queue: Arc<ReadyQueue>,
    reactor: Arc<Reactor>,
}

impl Task {
    fn schedule(self: Arc<Self>) {
        if !self.queued.swap(true, Ordering::AcqRel) {
            let reactor = Arc::clone(&self.reactor);
            let queue = Arc::clone(&self.queue);
            queue.lock().unwrap().push_back(self);
            reactor.notify();
        }
    }

    fn run(self: Arc<Self>) {
        self.queued.store(false, Ordering::Release);
        let waker = Waker::from(Arc::clone(&self));
        let mut cx = Context::from_waker(&waker);
        let mut slot = self.future.lock().unwrap();
        if let Some(future) = slot.as_mut()
            && future.as_mut().poll(&mut cx).is_ready()
        {
            *slot = None;
        }
    }
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        self.schedule();
    }
}

struct MainWaker {
    woken: AtomicBool,
    reactor: Arc<Reactor>,
}

impl Wake for MainWaker {
    fn wake(self: Arc<Self>) {
        self.woken.store(true, Ordering::Release);
        self.reactor.notify();
    }
}

#[derive(Clone)]
pub struct Runtime {
    reactor: Arc<Reactor>,
    queue: Arc<ReadyQueue>,
}

impl Runtime {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            reactor: Arc::new(Reactor::new()?),
            queue: Arc::default(),
        })
    }

    pub fn reactor(&self) -> Arc<Reactor> {
        Arc::clone(&self.reactor)
    }

    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        let shared = Arc::new(Mutex::new(JoinState {
            output: None,
            waker: None,
        }));
        let for_task = Arc::clone(&shared);
        let wrapped = async move {
            let output = future.await;
            let waker = {
                let mut state = for_task.lock().unwrap();
                state.output = Some(output);
                state.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        };
        Arc::new(Task {
            future: Mutex::new(Some(Box::pin(wrapped))),
            queued: AtomicBool::new(false),
            queue: Arc::clone(&self.queue),
            reactor: self.reactor(),
        })
        .schedule();
        JoinHandle { shared }
    }

    /// Drives `main` and all spawned tasks until `main` completes.
    pub fn block_on<F: Future>(&self, main: F) -> io::Result<F::Output> {
        let mut main = pin!(main);
        let flag = Arc::new(MainWaker {
            woken: AtomicBool::new(true),
            reactor: self.reactor(),
        });
        let waker = Waker::from(Arc::clone(&flag));
        let mut cx = Context::from_waker(&waker);

        loop {
            if flag.woken.swap(false, Ordering::AcqRel)
                && let Poll::Ready(output) = main.as_mut().poll(&mut cx)
            {
                return Ok(output);
            }

            // Run only what is queued now, so a busy task cannot starve I/O
            let batch = std::mem::take(&mut *self.queue.lock().unwrap());
            batch.into_iter().for_each(Task::run);

            let has_work =
                flag.woken.load(Ordering::Acquire) || !self.queue.lock().unwrap().is_empty();
            self.reactor.wait(has_work)?;
        }
    }
}

struct JoinState<T> {
    output: Option<T>,
    waker: Option<Waker>,
}

/// A future that resolves to the output of a spawned task.
/// Dropping it detaches the task. Await it only until it returns `Ready`.
pub struct JoinHandle<T> {
    shared: Arc<Mutex<JoinState<T>>>,
}

impl<T> Future for JoinHandle<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let mut state = self.shared.lock().unwrap();
        match state.output.take() {
            Some(output) => Poll::Ready(output),
            None => {
                state.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

