//! # 18. Consumer lag & backpressure
//!
//! **Consumer lag** = số message đã vào queue nhưng consumer chưa xử lý xong.
//! Producer nhanh hơn consumer => lag tăng mãi => latency tăng, RAM/đĩa phình.
//!
//! **Backpressure**: cho consumer "đẩy ngược" tín hiệu chậm lại cho producer, thay vì
//! để queue vô hạn. Với queue có giới hạn, producer phải chờ khi đầy.
//!
//! Phần 1: mô phỏng theo tick (xác định). Phần 2: `sync_channel` thật của Rust.

use std::sync::mpsc::sync_channel;
use std::thread;
use std::time::Duration;
use sysdesign::banner;

fn main() {
    banner("Phần 1: producer 10 msg/tick, consumer 6 msg/tick");
    let (produce, consume, ticks) = (10usize, 6usize, 8);

    // Queue không giới hạn: lag tăng đều mỗi tick.
    let mut lag = 0;
    print!("Không giới hạn  lag/tick: ");
    for _ in 0..ticks {
        lag += produce;
        lag -= consume.min(lag);
        print!("{lag:>3} ");
    }
    println!("  <- tăng mãi");

    // Queue giới hạn 20: producer bị chặn khi đầy => tốc độ vào bị kéo xuống bằng consumer.
    let cap = 20;
    let mut q = 0;
    print!("Giới hạn {cap}      lag/tick: ");
    for _ in 0..ticks {
        let accepted = produce.min(cap - q); // chỉ nhận được phần còn chỗ trống
        q += accepted;
        q -= consume.min(q);
        print!("{q:>3} ");
    }
    println!("  <- chặn ở mức an toàn");

    banner("Phần 2: sync_channel(2) thật – send() bị block khi đầy");
    // Dung lượng 2: producer chỉ chạy trước consumer tối đa ~2 message.
    let (tx, rx) = sync_channel::<u32>(2);
    let producer = thread::spawn(move || {
        for i in 0..6 {
            tx.send(i).unwrap(); // block nếu queue đầy => backpressure tự nhiên
            println!("  producer đã gửi {i}");
        }
    });
    for m in rx {
        thread::sleep(Duration::from_millis(30)); // consumer chậm
        println!("  consumer xử lý {m}");
    }
    producer.join().unwrap();
    println!("\nProducer bị kéo chậm theo consumer: không có hàng đợi nào phình vô hạn.");
    println!("Với Kafka: theo dõi consumer lag, scale thêm consumer (tối đa = số partition).");
}
