//! # 10. Saga vs 2PC: một hành động trải dài 3 service
//!
//! Đặt hàng = trừ tiền (Payment) + giữ hàng (Inventory) + tạo vận đơn (Shipping).
//! Mỗi service có DB riêng => không có 1 transaction chung.
//!
//! **2PC (two-phase commit)**: coordinator hỏi "sẵn sàng chưa?" (prepare), nếu TẤT CẢ
//! đồng ý thì ra lệnh commit, ngược lại abort. Đúng tuyệt đối nhưng *blocking*:
//! nếu coordinator chết sau prepare, các participant giữ khóa chờ mãi.
//!
//! **Saga**: chạy tuần tự từng bước local transaction; nếu bước k thất bại thì
//! chạy **compensation** (hoàn tác nghiệp vụ) cho các bước 1..k-1 theo thứ tự ngược.
//! Không giữ khóa dài, nhưng có trạng thái trung gian nhìn thấy được (không isolated).

use sysdesign::banner;

// ---------------------------- SAGA ----------------------------
struct Step {
    name: &'static str,
    action: fn() -> bool, // true = thành công
    compensate: fn(),     // hoàn tác nghiệp vụ
}

fn run_saga(steps: &[Step]) -> bool {
    let mut done: Vec<&Step> = vec![];
    for s in steps {
        print!("  [saga] {:<16}", s.name);
        if (s.action)() {
            println!("OK");
            done.push(s);
        } else {
            println!("THẤT BẠI -> hoàn tác các bước đã làm (ngược thứ tự)");
            for d in done.iter().rev() {
                (d.compensate)();
                println!("  [saga] compensate {}", d.name);
            }
            return false;
        }
    }
    true
}

// ---------------------------- 2PC ----------------------------
trait Participant {
    fn name(&self) -> &str;
    fn prepare(&mut self) -> bool; // "tôi hứa sẽ commit được" (đã giữ khóa)
    fn commit(&mut self);
    fn abort(&mut self);
}

struct Svc {
    name: &'static str,
    can_commit: bool,
    locked: bool,
}
impl Participant for Svc {
    fn name(&self) -> &str {
        self.name
    }
    fn prepare(&mut self) -> bool {
        self.locked = self.can_commit;
        self.can_commit
    }
    fn commit(&mut self) {
        self.locked = false;
    }
    fn abort(&mut self) {
        self.locked = false;
    }
}

fn two_phase_commit(ps: &mut Vec<Box<dyn Participant>>) -> bool {
    // Pha 1: prepare. Chỉ cần 1 người từ chối là abort tất cả.
    let votes: Vec<bool> = ps
        .iter_mut()
        .map(|p| {
            let v = p.prepare();
            println!(
                "  [2pc] prepare {:<10} -> {}",
                p.name(),
                if v { "YES" } else { "NO" }
            );
            v
        })
        .collect();
    let all_yes = votes.iter().all(|v| *v);
    // Pha 2: commit hoặc abort. (Nếu coordinator chết ngay tại đây, participant bị kẹt!)
    for p in ps.iter_mut() {
        if all_yes { p.commit() } else { p.abort() }
    }
    println!(
        "  [2pc] kết quả: {}",
        if all_yes { "COMMIT" } else { "ABORT" }
    );
    all_yes
}

fn main() {
    banner("Saga: bước Shipping thất bại");
    let steps = [
        Step {
            name: "Trừ tiền",
            action: || true,
            compensate: || {},
        },
        Step {
            name: "Giữ hàng",
            action: || true,
            compensate: || {},
        },
        Step {
            name: "Tạo vận đơn",
            action: || false,
            compensate: || {},
        }, // lỗi!
    ];
    let ok = run_saga(&steps);
    println!("  => saga thành công? {ok}");

    banner("2PC: một participant từ chối");
    let mut ps: Vec<Box<dyn Participant>> = vec![
        Box::new(Svc {
            name: "Payment",
            can_commit: true,
            locked: false,
        }),
        Box::new(Svc {
            name: "Inventory",
            can_commit: true,
            locked: false,
        }),
        Box::new(Svc {
            name: "Shipping",
            can_commit: false,
            locked: false,
        }),
    ];
    two_phase_commit(&mut ps);

    println!(
        "\nChọn gì? 2PC khi cần atomic tuyệt đối trong hệ thống cùng quản trị (vd XA trong 1 DB cluster)."
    );
    println!("Saga cho microservice: chấp nhận eventual consistency, đổi lại không khóa lâu.");
}
