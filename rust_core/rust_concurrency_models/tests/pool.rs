use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use concurrency_models::pool::ThreadPool;

#[test]
fn drop_runs_every_queued_job() {
    for _ in 0..100 {
        let done = Arc::new(AtomicUsize::new(0));
        let pool = ThreadPool::new(4);
        for _ in 0..200 {
            let done = Arc::clone(&done);
            pool.execute(move || {
                done.fetch_add(1, Ordering::Relaxed);
            });
        }
        drop(pool);
        assert_eq!(done.load(Ordering::Relaxed), 200);
    }
}

#[test]
fn panicking_job_does_not_kill_the_worker() {
    let done = Arc::new(AtomicUsize::new(0));
    let pool = ThreadPool::new(1);
    pool.execute(|| panic!("expected panic in test"));
    let flag = Arc::clone(&done);
    pool.execute(move || {
        flag.store(1, Ordering::Relaxed);
    });
    drop(pool);
    assert_eq!(done.load(Ordering::Relaxed), 1);
}
