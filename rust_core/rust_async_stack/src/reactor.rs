//! Reactor: translate OS readiness events and timer expiry into `wake()` calls.

use std::{
    collections::{BTreeMap, HashMap},
    io,
    sync::{
        Mutex,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    task::Waker,
    time::{Duration, Instant},
};

use mio::{Events, Interest, Poll, Registry, Token, event::Source};

/// Reserved token used to interrupt a blocking `poll` from any thread.
const NOTIFY: Token = Token(usize::MAX);

#[derive(Debug, Clone, Copy)]
pub enum Direction {
    Read,
    Write,
}

pub(crate) type TimerKey = (Instant, u64);

#[derive(Default)]
struct IoWakers {
    read: Option<Waker>,
    write: Option<Waker>,
}

pub struct Reactor {
    poller: Mutex<(Poll, Events)>,
    registry: Registry,
    notifier: mio::Waker,
    io: Mutex<HashMap<Token, IoWakers>>,
    timers: Mutex<BTreeMap<TimerKey, Waker>>,
    next_token: AtomicUsize,
    next_timer: AtomicU64,
}

impl Reactor {
    pub(crate) fn new() -> io::Result<Self> {
        let poll = Poll::new()?; //epoll_create1 on Linux, kqueue on macOS
        let registry = poll.registry().try_clone()?;
        let notifier = mio::Waker::new(&registry, NOTIFY)?;
        Ok(Self {
            poller: Mutex::new((poll, Events::with_capacity(256))),
            registry,
            notifier,
            io: Mutex::default(),
            timers: Mutex::default(),
            next_token: AtomicUsize::new(0),
            next_timer: AtomicU64::new(0),
        })
    }

    /// Add a source to the OS interest list (`epoll_ctl(ADD)`).
    pub(crate) fn register(&self, source: &mut impl Source) -> io::Result<Token> {
        let token = Token(self.next_token.fetch_add(1, Ordering::Relaxed));
        self.registry
            .reregister(source, token, Interest::READABLE | Interest::WRITABLE)?;
        self.io.lock().unwrap().insert(token, IoWakers::default());
        Ok(token)
    }

    pub(crate) fn deregister(&self, source: &mut impl Source, token: Token) {
        let _ = self.registry.deregister(source);
        self.io.lock().unwrap().remove(&token);
    }

    /// Remember who to wake when `token` becomes ready. The latest waker wins.
    pub(crate) fn set_io_waker(&self, token: Token, direction: Direction, waker: &Waker) {
        if let Some(entry) = self.io.lock().unwrap().get_mut(&token) {
            let slot = match direction {
                Direction::Read => &mut entry.read,
                Direction::Write => &mut entry.write,
            };
            *slot = Some(waker.clone());
        }
    }

    pub(crate) fn new_timer_key(&self, deadline: Instant) -> TimerKey {
        (deadline, self.next_timer.fetch_add(1, Ordering::Relaxed))
    }

    pub(crate) fn set_timer(&self, key: TimerKey, waker: &Waker) {
        self.timers.lock().unwrap().insert(key, waker.clone());
    }

    pub(crate) fn cancel_timer(&self, key: TimerKey) {
        self.timers.lock().unwrap().remove(&key);
    }

    pub(crate) fn notify(&self) {
        self.notifier.wake().expect("failed to notify the reactor");
    }

    /// One turn of the event loop. Blocks only when the executor has no work.
    pub(crate) fn wait(&self, has_work: bool) -> io::Result<()> {
        let timeout = if has_work {
            Some(Duration::ZERO)
        } else {
            self.timers
                .lock()
                .unwrap()
                .first_key_value()
                .map(|((deadline, _), _)| deadline.saturating_duration_since(Instant::now()))
        };

        let mut ready = Vec::new();
        {
            let mut guard = self.poller.lock().unwrap();
            let (poll, events) = &mut *guard;
            match poll.poll(events, timeout) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::Interrupted => return Ok(()),
                Err(e) => return Err(e),
            }

            let mut io = self.io.lock().unwrap();
            for event in events.iter() {
                let Some(entry) = io.get_mut(&event.token()) else {
                    continue;
                };
                if event.is_readable() || event.is_read_closed() || event.is_error() {
                    ready.extend(entry.read.take());
                }
                if event.is_writable() || event.is_write_closed() || event.is_error() {
                    ready.extend(entry.write.take());
                }
            }
        }

        let now = Instant::now();
        {
            let mut timers = self.timers.lock().unwrap();
            while let Some(entry) = timers.first_entry() {
                if entry.key().0 > now {
                    break;
                }
                ready.push(entry.remove());
            }
        }

        ready.into_iter().for_each(Waker::wake);
        Ok(())
    }
}
