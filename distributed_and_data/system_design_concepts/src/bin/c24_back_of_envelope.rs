//! # 24. Tính nhẩm (back-of-the-envelope): 1M request/ngày chỉ ~12 request/giây
//!
//! Con số lớn nghe đáng sợ nhưng chia ra theo giây thì thường nhỏ. Thói quen cần có:
//!   * 1 ngày ≈ 86,400 giây ≈ 10^5 giây (làm tròn để nhẩm nhanh).
//!   * QPS trung bình = request/ngày / 86,400.
//!   * Peak thường gấp 2-10x trung bình => thiết kế theo PEAK, không theo trung bình.
//!   * Dung lượng = số bản ghi * kích thước * hệ số replication * thời gian giữ.
//!
//! Dùng: `cargo run --bin c24_back_of_envelope -- <request_mỗi_ngày> <bytes_mỗi_request>`
//! Mặc định: 1,000,000 request/ngày, 2 KB mỗi request.

use sysdesign::banner;

const SECONDS_PER_DAY: f64 = 86_400.0;

fn human_bytes(b: f64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB", "PB"];
    let (mut v, mut i) = (b, 0);
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    format!("{v:.2} {}", units[i])
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let per_day: f64 = args
        .get(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_000_000.0);
    let bytes_per_req: f64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2048.0);

    banner(&format!(
        "Ước lượng cho {per_day:.0} request/ngày, {bytes_per_req:.0} B/request"
    ));

    let avg_qps = per_day / SECONDS_PER_DAY;
    let peak_factor = 10.0; // giả định giờ cao điểm gấp 10 lần trung bình
    let peak_qps = avg_qps * peak_factor;
    println!("QPS trung bình : {avg_qps:.1} req/s");
    println!("QPS cao điểm   : {peak_qps:.1} req/s (x{peak_factor})");

    // Băng thông mạng.
    let bw = peak_qps * bytes_per_req;
    println!("Băng thông peak: {}/s", human_bytes(bw));

    // Dung lượng lưu trữ: 1 năm, replication x3.
    let per_year = per_day * 365.0 * bytes_per_req;
    println!(
        "Lưu trữ / năm  : {} (x3 replica = {})",
        human_bytes(per_year),
        human_bytes(per_year * 3.0)
    );

    // Số server: giả sử 1 server xử lý ~500 req/s, chừa 50% headroom.
    let per_server = 500.0;
    let servers = (peak_qps / (per_server * 0.5)).ceil().max(2.0); // tối thiểu 2 để chịu lỗi
    println!("Số server (500 req/s/server, 50% headroom, tối thiểu 2): {servers}");

    banner("Bảng tham chiếu nhanh");
    println!("{:>16} | {:>10}", "request/ngày", "~ req/s");
    for d in [1e5, 1e6, 1e7, 1e8, 1e9] {
        println!("{:>16.0} | {:>10.1}", d, d / SECONDS_PER_DAY);
    }
    println!("\nQuy tắc nhớ: 1M/ngày ≈ 12/s, 100M/ngày ≈ 1,200/s, 1B/ngày ≈ 12,000/s.");
}
