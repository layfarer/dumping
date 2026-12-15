//! Ch14: async fn in traits
//!
//! Since Rust 1.75 you can write `async fn` directly in a trait (this is what
//! the `async_trait` crate used to emulate by boxing every future).
//!
//! Three things to know:
//!   1. Native `async fn` in traits is great for GENERIC code (static dispatch).
//!   2. The returned future has an UNNAMED type. If you need it to be `Send`
//!      (e.g. for tokio::spawn), spell the method as
//!      `fn f(&self) -> impl Future<Output = T> + Send`.
//!   3. Traits with `async fn` are NOT dyn compatible. For `dyn` you either
//!      return `Pin<Box<dyn Future>>` yourself, or use the `async_trait` crate
//!      (which does exactly that).
//!
//! This chapter has no dependencies, so it ships a tiny `block_on`.
#![allow(dead_code)]

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// A minimal executor: poll until Ready. Fine for futures that never really wait.
fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

// ---------------------------------------------------------------------------
// 1. Native async fn in trait + generic usage
// ---------------------------------------------------------------------------
trait Repo {
    async fn find(&self, id: u32) -> Option<String>;
}

struct MemRepo;
impl Repo for MemRepo {
    async fn find(&self, id: u32) -> Option<String> {
        if id == 1 { Some("alice".into()) } else { None }
    }
}

async fn greet<R: Repo>(repo: &R, id: u32) -> String {
    match repo.find(id).await {
        Some(name) => format!("hello {name}"),
        None => "who?".into(),
    }
}

// This does NOT compile: the trait is not dyn compatible.
// async fn greet_dyn(repo: &dyn Repo) { .. }
//   ^ error[E0038]: the trait `Repo` is not dyn compatible
//     because method `find` is `async`

// ---------------------------------------------------------------------------
// 2. Promise that the future is Send (needed for multi-threaded runtimes)
// ---------------------------------------------------------------------------
// `-> impl Future + Send` is the desugared form of `async fn` plus a Send bound.
// Implementors may still write `async fn`, as long as their future is Send.
trait SendRepo {
    fn find_send(&self, id: u32) -> impl Future<Output = Option<String>> + Send;
}

struct SendMemRepo;
impl SendRepo for SendMemRepo {
    async fn find_send(&self, id: u32) -> Option<String> {
        if id == 2 { Some("bob".into()) } else { None }
    }
}

// Now generic code can prove the future is Send, e.g. before tokio::spawn.
fn assert_send_future<F: Future + Send>(f: F) -> F {
    f
}

// ---------------------------------------------------------------------------
// 3. dyn-compatible version: box the future manually
// ---------------------------------------------------------------------------
type BoxFut<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

trait DynRepo: Send + Sync {
    fn find_boxed<'a>(&'a self, id: u32) -> BoxFut<'a, Option<String>>;
}

struct DynMemRepo;
impl DynRepo for DynMemRepo {
    fn find_boxed<'a>(&'a self, id: u32) -> BoxFut<'a, Option<String>> {
        Box::pin(async move { if id == 3 { Some("carol".into()) } else { None } })
    }
}
// The `async_trait` crate rewrites `async fn` into exactly this shape, so
// `#[async_trait] trait UserRepository` works with `Arc<dyn UserRepository>`.
// Cost: one heap allocation per call.

fn main() {
    println!("--- native async fn (static dispatch)");
    println!("{}", block_on(greet(&MemRepo, 1)));
    println!("{}", block_on(greet(&MemRepo, 9)));

    println!("--- Send future");
    let fut = assert_send_future(SendMemRepo.find_send(2));
    println!("{:?}", block_on(fut));

    println!("--- dyn via boxed future");
    let repo: Box<dyn DynRepo> = Box::new(DynMemRepo);
    println!("{:?}", block_on(repo.find_boxed(3)));
}

