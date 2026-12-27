//! Lesson 1: a future is just a value with a `poll` method.

use std::{
    pin::Pin,
    task::{Context, Poll, Waker},
};

struct CountDown(u32);

impl Future for CountDown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.0 == 0 {
            return Poll::Ready("liftoff");
        }
        self.0 -= 1;
        cx.waker().wake_by_ref(); // "poll me again"
        Poll::Pending
    }
}

fn main() {
    // No runtime: we play the executor by hand
    let mut cx = Context::from_waker(Waker::noop());
    let mut future = CountDown(3);
    for n in 1.. {
        let result = Pin::new(&mut future).poll(&mut cx);
        println!("poll #{n}: {result:?}");
        if result.is_ready() {
            break;
        }
    }
}
