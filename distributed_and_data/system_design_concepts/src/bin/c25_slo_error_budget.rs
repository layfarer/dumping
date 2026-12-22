//! # 25. SLO: quyết định "hoạt động tốt" nghĩa là gì TRƯỚC khi xây alert
//!
//! * **SLI** (indicator): đại lượng đo được, vd "% request trả về thành công < 300ms".
//! * **SLO** (objective): mục tiêu cho SLI, vd "99.9% trong 30 ngày".
//! * **Error budget** = 1 - SLO = lượng lỗi được phép. 99.9% / 30 ngày => 43.2 phút "hỏng".
//! * **Burn rate** = tốc độ tiêu error budget so với mức "vừa đủ hết ở cuối kỳ".
//!   burn rate 1 = tiêu đúng kế hoạch; 14.4 = hết budget 30 ngày chỉ trong ~2 ngày.
//!
//! Alert tốt dựa trên burn rate (đau thật sự), không dựa trên "CPU > 80%".

use sysdesign::{Rng, banner};

const SLO: f64 = 0.999;
const WINDOW_MINUTES: f64 = 30.0 * 24.0 * 60.0; // 43,200 phút

fn main() {
    banner("Error budget của các mức SLO (cửa sổ 30 ngày)");
    println!("{:>8} | {:>22}", "SLO", "downtime cho phép");
    for slo in [0.99, 0.999, 0.9999, 0.99999] {
        println!(
            "{:>7.3}% | {:>16.1} phút",
            slo * 100.0,
            (1.0 - slo) * WINDOW_MINUTES
        );
    }

    banner("Mô phỏng: sự cố làm tăng tỉ lệ lỗi trong 1 giờ");
    // Mỗi phút ~1000 request. Nền: 0.02% lỗi. Sự cố ở phút 600-659: 5% lỗi.
    let mut rng = Rng::new(9);
    let per_min = 1000u64;
    let mut errors_per_min = vec![];
    for m in 0..1440 {
        // 1 ngày
        let err_rate = if (600..660).contains(&m) {
            0.05
        } else {
            0.0002
        };
        let errs = (0..per_min).filter(|_| rng.chance(err_rate)).count() as u64;
        errors_per_min.push(errs);
    }

    let budget_fraction = 1.0 - SLO; // 0.1% lỗi được phép
    let burn_rate = |from: usize, to: usize| -> f64 {
        let errs: u64 = errors_per_min[from..to].iter().sum();
        let total = (to - from) as u64 * per_min;
        (errs as f64 / total as f64) / budget_fraction
    };

    // Đánh giá burn rate trên các cửa sổ khác nhau, tại thời điểm phút 659 (cuối sự cố).
    let now = 660;
    println!(
        "Burn rate cửa sổ 5 phút : {:>6.1}x",
        burn_rate(now - 5, now)
    );
    println!(
        "Burn rate cửa sổ 1 giờ  : {:>6.1}x",
        burn_rate(now - 60, now)
    );
    println!("Burn rate cả ngày       : {:>6.1}x", burn_rate(0, 1440));

    // Alert nhiều cửa sổ (kiểu Google SRE): cả cửa sổ dài VÀ ngắn cùng vượt ngưỡng.
    let page = burn_rate(now - 60, now) > 14.4 && burn_rate(now - 5, now) > 14.4;
    println!("\nPAGE (burn rate > 14.4x ở cả 1h và 5m)? {page}");
    println!(
        "  - cửa sổ dài: lọc nhiễu thoáng qua; cửa sổ ngắn: để alert tắt nhanh khi đã hết lỗi."
    );

    let total_errs: u64 = errors_per_min.iter().sum();
    let budget_total = budget_fraction * per_min as f64 * WINDOW_MINUTES;
    println!(
        "\nSự cố 1 giờ đã tiêu {:.1}% error budget cả tháng.",
        total_errs as f64 * 100.0 / budget_total
    );
}
