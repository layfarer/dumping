//! # 20. Dead letter queue: 1 message hỏng không được chặn 1 triệu message tốt
//!
//! "Poison message": message luôn làm consumer lỗi (JSON sai, dữ liệu không hợp lệ).
//! Nếu consumer cứ retry mãi message đầu hàng đợi thì toàn bộ phía sau bị kẹt
//! (head-of-line blocking).
//!
//! DLQ: sau K lần thất bại, đẩy message sang queue riêng (dead letter queue) để
//! điều tra / replay sau, và đi tiếp. Nhớ có alert khi DLQ không rỗng!

use std::collections::VecDeque;
use sysdesign::banner;

/// Xử lý message: chuỗi "BAD" luôn thất bại (poison).
fn process(msg: &str) -> Result<(), String> {
    if msg == "BAD" {
        Err("không parse được".into())
    } else {
        Ok(())
    }
}

fn main() {
    let input = ["m1", "m2", "BAD", "m4", "m5", "m6"];

    banner("Không DLQ: retry vô hạn trên message hỏng");
    let mut q: VecDeque<&str> = input.iter().copied().collect();
    let mut processed = vec![];
    let mut steps = 0;
    while let Some(m) = q.front().copied() {
        steps += 1;
        if steps > 5 {
            // chặn vòng lặp vô tận trong demo
            println!(
                "... đã thử {steps} lần mà vẫn kẹt ở '{m}'. Còn {} message chưa được đụng tới!",
                q.len() - 1
            );
            break;
        }
        match process(m) {
            Ok(()) => {
                processed.push(m);
                q.pop_front();
            }
            Err(e) => println!("lỗi '{m}': {e} -> retry"),
        }
    }
    println!("Đã xử lý: {processed:?}");

    banner("Có DLQ: tối đa 3 lần thử, quá thì đẩy sang DLQ");
    let max_attempts = 3;
    let mut q: VecDeque<&str> = input.iter().copied().collect();
    let (mut processed, mut dlq) = (vec![], vec![]);
    while let Some(m) = q.pop_front() {
        let mut attempt = 0;
        loop {
            attempt += 1;
            match process(m) {
                Ok(()) => {
                    processed.push(m);
                    break;
                }
                Err(e) if attempt >= max_attempts => {
                    println!("'{m}' lỗi {attempt} lần ({e}) -> chuyển vào DLQ");
                    dlq.push((m, e));
                    break;
                }
                Err(_) => {} // thử lại
            }
        }
    }
    println!("Đã xử lý: {processed:?}");
    println!("DLQ     : {dlq:?}");
    println!(
        "\nBước tiếp theo trong thực tế: alert khi DLQ > 0, sửa bug rồi replay lại message từ DLQ."
    );
}
