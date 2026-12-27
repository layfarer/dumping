//! Lesson 6: M tasks on N threads with work stealing.

use std::{collections::BTreeMap, sync::mpsc::channel, thread, time::Duration};

use concurrency_models::pool::ThreadPool;

fn main() {
    let pool = ThreadPool::new(4);
    let (tx, rx) = channel();

    for task in 0..40u64 {
        let tx = tx.clone();
        pool.execute(move || {
            // Uneven work: idle workers steal from busy ones
            thread::sleep(Duration::from_millis(if task % 4 == 0 { 20 } else { 1 }));
            tx.send(thread::current().id()).unwrap();
        });
    }
    drop(tx);

    let mut per_worker = BTreeMap::new();
    for id in rx {
        *per_worker.entry(format!("{id:?}")).or_insert(0) += 1;
    }
    println!("tasks per worker: {per_worker:?}");
}
