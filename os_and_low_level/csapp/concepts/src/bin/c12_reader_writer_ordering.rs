use std::sync::{Mutex, RwLock};
use std::thread;
use std::time::Duration;

fn readers_writers() {
    // Many readers at once, or exactly one writer.
    let data = RwLock::new(vec![1, 2, 3]);
    thread::scope(|s| {
        for id in 0..3 {
            let data = &data;
            s.spawn(move || {
                let r = data.read().unwrap();
                println!("reader {id} sees {:?}", *r);
            });
        }
        s.spawn(|| data.write().unwrap().push(4)); // exclusive access
    });
    println!("final = {:?}", data.read().unwrap());
}

fn lock_ordering() {
    let a = Mutex::new(0);
    let b = Mutex::new(0);
    thread::scope(|s| {
        // Both threads take a then b. If one took b then a, it could deadlock.
        for _ in 0..2 {
            s.spawn(|| {
                let mut ga = a.lock().unwrap();
                thread::sleep(Duration::from_millis(10));
                let mut gb = b.lock().unwrap();
                *ga += 1;
                *gb += 1;
            });
        }
    });
    println!("a = {}, b = {}", a.lock().unwrap(), b.lock().unwrap());
}

fn main() {
    readers_writers();
    lock_ordering();
}
