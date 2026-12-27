//! Timers and a timeout combinator.

use std::{
    pin::{Pin, pin},
    sync::Arc,
    task::{Context, Poll},
    time::{Duration, Instant},
};

use crate::reactor::{Reactor, TimerKey};

pub struct Sleep {
    reactor: Arc<Reactor>,
    key: TimerKey,
}

pub fn sleep(reactor: Arc<Reactor>, duration: Duration) -> Sleep {
    let key = reactor.new_timer_key(Instant::now() + duration);
    Sleep { reactor, key }
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if Instant::now() >= self.key.0 {
            return Poll::Ready(());
        }
        self.reactor.set_timer(self.key, cx.waker());
        Poll::Pending
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        self.reactor.cancel_timer(self.key);
    }
}

pub async fn timeout<F: Future>(
    reactor: Arc<Reactor>,
    duration: Duration,
    future: F,
) -> Option<F::Output> {
    let mut future = pin!(future);
    let mut timer = pin!(sleep(reactor, duration));
    std::future::poll_fn(|cx| {
        if let Poll::Ready(output) = future.as_mut().poll(cx) {
            return Poll::Ready(Some(output));
        }
        timer.as_mut().poll(cx).map(|()| None)
    })
    .await
}
