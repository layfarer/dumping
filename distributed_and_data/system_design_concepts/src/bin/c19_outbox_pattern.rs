//! # 19. Outbox pattern: lưu DB và phát event mà không mất cái nào
//!
//! Bài toán "dual write": đơn hàng phải (1) lưu vào DB và (2) publish event
//! `OrderCreated` lên broker. Hai hệ thống khác nhau => không có transaction chung.
//!   * Lưu DB xong rồi crash trước khi publish  => event MẤT.
//!   * Publish trước rồi DB lỗi                  => event "ma", đơn không tồn tại.
//!
//! Outbox: trong CÙNG 1 transaction DB, ghi cả bảng `orders` lẫn bảng `outbox`.
//! Một tiến trình *relay* riêng đọc outbox, publish lên broker, rồi đánh dấu đã gửi.
//! Nếu relay crash giữa chừng thì lần sau gửi lại => at-least-once, nên consumer
//! cần dedupe (xem c16).

use sysdesign::banner;

#[derive(Default, Clone)]
struct Db {
    orders: Vec<u32>,
    outbox: Vec<(u32, bool)>, // (order_id, đã publish chưa)
}

impl Db {
    /// Transaction giả lập: mọi thay đổi hoặc cùng có hiệu lực, hoặc không gì cả.
    fn transaction<F: FnOnce(&mut Db)>(&mut self, f: F) {
        let mut copy = self.clone();
        f(&mut copy);
        *self = copy; // commit nguyên tử
    }
}

#[derive(Default)]
struct Broker {
    events: Vec<u32>,
}

fn main() {
    banner("Dual write ngây thơ: crash giữa 2 bước");
    let mut db = Db::default();
    let mut broker = Broker::default();
    db.orders.push(1); // bước 1: lưu DB xong
    let crashed = true; // 💥 process chết ở đây
    if !crashed {
        broker.events.push(1);
    } // bước 2: không bao giờ chạy
    println!(
        "DB có đơn {:?}, broker có event {:?}  <- đơn tồn tại nhưng KHÔNG ai biết!",
        db.orders, broker.events
    );

    banner("Outbox: ghi order + outbox trong 1 transaction");
    let mut db = Db::default();
    let mut broker = Broker::default();
    db.transaction(|tx| {
        tx.orders.push(1);
        tx.outbox.push((1, false)); // ghi ý định phát event cùng lúc với dữ liệu nghiệp vụ
    });
    println!(
        "Sau transaction: orders={:?}, outbox={:?}",
        db.orders, db.outbox
    );

    // Relay lần 1: publish xong nhưng crash TRƯỚC khi đánh dấu đã gửi.
    for (id, sent) in db.outbox.iter() {
        if !*sent {
            broker.events.push(*id);
        }
    }
    println!(
        "Relay publish rồi crash trước khi mark => broker: {:?}, outbox vẫn chưa mark",
        broker.events
    );

    // Relay khởi động lại: thấy bản ghi chưa mark => gửi lại (trùng!) rồi mark.
    for entry in db.outbox.iter_mut() {
        if !entry.1 {
            broker.events.push(entry.0);
            entry.1 = true;
        }
    }
    println!(
        "Relay chạy lại => broker: {:?}  <- không mất event, nhưng có thể TRÙNG",
        broker.events
    );
    println!("=> at-least-once; consumer phải idempotent (dedupe theo order_id).");
}
