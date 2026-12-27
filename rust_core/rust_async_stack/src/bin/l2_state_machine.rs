//! Lesson 2: what `async fn` compiles to, written by hand next to the original.

use std::{
    pin::Pin,
    task::{Context, Poll, Waker},
};

/// Returns `Pending` exactly once.
#[derive(Default)]
struct YieldNow {
    yielded: bool,
}

impl Future for YieldNow {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            return Poll::Ready(());
        }
        self.yielded = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

// The version you write
async fn add_sugar(a: u32, b: u32) -> u32 {
    YieldNow::default().await;
    let sum = a + b;
    YieldNow::default().await;
    sum * 10
}

// Roughly what the compiler generates
enum AddMachine {
    Start { a: u32, b: u32 },
    First { a: u32, b: u32, fut: YieldNow },
    Second { sum: u32, fut: YieldNow },
    Done,
}

impl Future for AddMachine {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        // All fields are `Unpin`, so `&mut *self` is allowed here
        loop {
            match &mut *self {
                Self::Start { a, b } => {
                    let (a, b) = (*a, *b);
                    let fut = YieldNow::default();
                    *self = Self::First { a, b, fut };
                }
                Self::First { a, b, fut } => {
                    if Pin::new(fut).poll(cx).is_pending() {
                        return Poll::Pending;
                    }
                    let sum = *a + *b;
                    let fut = YieldNow::default();
                    *self = Self::Second { sum, fut };
                }
                Self::Second { sum, fut } => {
                    if Pin::new(fut).poll(cx).is_pending() {
                        return Poll::Pending;
                    }
                    let out = *sum * 10;
                    *self = Self::Done;
                    return Poll::Ready(out);
                }
                Self::Done => panic!("polled after completion"),
            }
        }
    }
}

fn drive(name: &str, future: impl Future<Output = u32>) {
    let mut future = Box::pin(future);
    println!("{name}: size = {} bytes", size_of_val(&*future));
    let mut cx = Context::from_waker(Waker::noop());
    for n in 1.. {
        let result = future.as_mut().poll(&mut cx);
        println!("  poll #{n}: {result:?}");
        if result.is_ready() {
            break;
        }
    }
}

fn main() {
    drive("async fn", add_sugar(1, 2));
    drive("by hand", AddMachine::Start { a: 1, b: 2 });
}
