//! # 21. Cache stampede: chuyện gì xảy ra khi hot key hết hạn
//!
//! Một key cực nóng (vd trang chủ) hết TTL. Trong khoảnh khắc đó, hàng trăm request
//! cùng thấy "cache miss" và cùng chạy query nặng xuống DB => DB quá tải, có thể sập.
//!
//! Cách chống:
//!   1. **Single-flight / lock theo key**: chỉ 1 request đi tính lại, số còn lại chờ kết quả.
//!   2. **TTL jitter**: cộng ngẫu nhiên vào TTL để các key không hết hạn cùng lúc.
//!   3. **Stale-while-revalidate**: trả bản cũ trong lúc refresh nền.
//!
//! Demo dùng thread thật: 20 thread cùng đọc 1 key vừa hết hạn.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;
use sysdesign::banner;

/// "DB" chậm: mỗi lần gọi tốn 50ms và tăng bộ đếm để ta biết bị đánh bao nhiêu lần.
fn slow_db_query(hits: &AtomicUsize) -> String {
    hits.fetch_add(1, Ordering::SeqCst);
    thread::sleep(Duration::from_millis(50));
    "dữ liệu trang chủ".to_string()
}

fn run(protected: bool) -> usize {
    let cache: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None)); // None = vừa hết hạn
    let rebuild_lock = Arc::new(Mutex::new(())); // khóa riêng cho việc tính lại (single-flight)
    let db_hits = Arc::new(AtomicUsize::new(0));
    let threads = 20;
    let start = Arc::new(Barrier::new(threads)); // ép 20 thread cùng bắt đầu một lúc

    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let (cache, rebuild_lock, db_hits, start) = (
                cache.clone(),
                rebuild_lock.clone(),
                db_hits.clone(),
                start.clone(),
            );
            thread::spawn(move || {
                start.wait();
                if let Some(v) = cache.lock().unwrap().clone() {
                    return v;
                } // cache hit
                if !protected {
                    // Mọi thread đều thấy miss và cùng chạy xuống DB.
                    let v = slow_db_query(&db_hits);
                    *cache.lock().unwrap() = Some(v.clone());
                    return v;
                }
                // Có bảo vệ: chỉ thread giành được khóa mới tính lại.
                let _guard = rebuild_lock.lock().unwrap();
                // Double-check: lúc chờ khóa, thread khác có thể đã điền cache rồi.
                if let Some(v) = cache.lock().unwrap().clone() {
                    return v;
                }
                let v = slow_db_query(&db_hits);
                *cache.lock().unwrap() = Some(v.clone());
                v
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    db_hits.load(Ordering::SeqCst)
}

fn main() {
    banner("20 request đồng thời vào hot key vừa hết hạn");
    println!("Không bảo vệ : {} truy vấn xuống DB (stampede)", run(false));
    println!("Single-flight: {} truy vấn xuống DB", run(true));
}
