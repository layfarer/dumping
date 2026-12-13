//! # 06. Isolation levels: hai transaction "đúng" vẫn làm mất 1 update
//!
//! Mỗi transaction tự nó đều đúng: đọc số dư, cộng 10, ghi lại.
//! Nhưng nếu 2 transaction đan xen nhau, cả hai cùng đọc 100 và cùng ghi 110
//! => số dư cuối là 110 thay vì 120. Đây là **lost update**.
//!
//! Để quan sát được, ta KHÔNG dùng thread (kết quả sẽ ngẫu nhiên) mà tự
//! viết tay thứ tự đan xen từng bước.
//!
//! Cách sửa:
//!   1. Khóa dòng (SELECT ... FOR UPDATE) – giao dịch sau phải chờ.
//!   2. Optimistic concurrency / compare-and-set: ghi kèm version, sai version thì retry.

use sysdesign::banner;

/// "Dòng" trong DB: giá trị + version (tăng mỗi lần ghi thành công).
struct Row {
    balance: i64,
    version: u64,
}

impl Row {
    /// Compare-and-set: chỉ ghi nếu version vẫn là version mình đã đọc.
    fn cas(&mut self, expected_version: u64, new_balance: i64) -> bool {
        if self.version == expected_version {
            self.balance = new_balance;
            self.version += 1;
            true
        } else {
            false
        }
    }
}

fn main() {
    banner("Lost update (không bảo vệ)");
    let mut row = Row {
        balance: 100,
        version: 0,
    };
    // Đan xen: T1 đọc, T2 đọc, T1 ghi, T2 ghi.
    let t1_read = row.balance; // T1 thấy 100
    let t2_read = row.balance; // T2 cũng thấy 100
    row.balance = t1_read + 10; // T1 ghi 110
    row.balance = t2_read + 10; // T2 ghi đè 110 => update của T1 biến mất
    println!("Kỳ vọng 120, thực tế {}  <- mất 1 update!", row.balance);

    banner("Sửa bằng optimistic locking (compare-and-set)");
    let mut row = Row {
        balance: 100,
        version: 0,
    };
    let (t1_bal, t1_ver) = (row.balance, row.version); // T1 đọc
    let (t2_bal, t2_ver) = (row.balance, row.version); // T2 đọc

    println!(
        "T1 ghi {}: {}",
        t1_bal + 10,
        if row.cas(t1_ver, t1_bal + 10) {
            "OK"
        } else {
            "XUNG ĐỘT"
        }
    );
    let ok = row.cas(t2_ver, t2_bal + 10);
    println!(
        "T2 ghi {}: {}",
        t2_bal + 10,
        if ok {
            "OK"
        } else {
            "XUNG ĐỘT -> phải đọc lại và thử lại"
        }
    );

    // T2 retry: đọc lại giá trị mới rồi áp dụng.
    let (bal, ver) = (row.balance, row.version);
    assert!(row.cas(ver, bal + 10));
    println!("Sau retry, số dư = {} (đúng 120)", row.balance);

    println!("\nGhi chú: READ COMMITTED không chặn được lost update kiểu này.");
    println!("REPEATABLE READ/SNAPSHOT một số DB phát hiện được, SERIALIZABLE luôn chặn.");
}
