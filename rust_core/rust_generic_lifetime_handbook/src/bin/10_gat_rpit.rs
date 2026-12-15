//! Lesson 10: generic associated types (GATs), edition 2024 capture rules,
//! and generic async closures.

/// An iterator whose items borrow from the iterator itself.
/// `std::iter::Iterator` cannot express this: its `Item` has no lifetime.
trait LendingIterator {
    type Item<'a>
    where
        Self: 'a;

    fn next(&mut self) -> Option<Self::Item<'_>>;
}

/// Overlapping MUTABLE windows. Each window must be released
/// before the next one is requested.
struct WindowsMut<'s> {
    data: &'s mut [u64],
    pos: usize,
}

impl LendingIterator for WindowsMut<'_> {
    type Item<'a>
        = &'a mut [u64]
    where
        Self: 'a;

    fn next(&mut self) -> Option<Self::Item<'_>> {
        let window = self.data.get_mut(self.pos..self.pos + 2)?;
        self.pos += 1;
        Some(window)
    }
}

/// Edition 2024: return-position `impl Trait` captures ALL lifetimes
/// in scope by default, so `+ '_` is no longer needed.
fn doubled(values: &[u32]) -> impl Iterator<Item = u32> {
    values.iter().map(|v| v * 2)
}

/// `use<..>` states precisely what is captured. The result does not borrow
/// `values`, because only the length is read before returning.
fn indices(values: &[u32]) -> impl Iterator<Item = usize> + use<> {
    0..values.len()
}

/// `AsyncFn` bounds (stable since 1.85) accept `async |x| ..` closures.
async fn run_twice<F>(f: F) -> u32
where
    F: AsyncFn(u32) -> u32,
{
    f(f(1).await).await
}

/// Minimal executor for futures that never wait, to avoid dependencies.
fn block_on<T>(future: impl Future<Output = T>) -> T {
    use std::task::{Context, Poll, Waker};
    let mut future = std::pin::pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

fn main() {
    // Running prefix sum, in place.
    let mut data = [1, 2, 3, 4];
    let mut windows = WindowsMut { data: &mut data, pos: 0 };
    while let Some(w) = windows.next() {
        w[1] += w[0];
    }
    println!("prefix sums = {data:?}");

    let mut values = vec![1, 2, 3];
    println!("doubled = {:?}", doubled(&values).collect::<Vec<_>>());

    let idx = indices(&values);
    values.push(4); // allowed: `idx` does not borrow `values`
    println!("indices = {:?}, values = {values:?}", idx.collect::<Vec<_>>());

    let step = 10;
    let result = block_on(run_twice(async |x| x + step));
    println!("async = {result}");
}
