//! # 01. B-tree vs LSM tree
//!
//! * **B-tree**: dữ liệu nằm trong các page cố định trên đĩa, sắp xếp sẵn.
//!   - Đọc: rất nhanh (đi từ root xuống leaf, ~3-4 page).
//!   - Ghi: phải tìm đúng page rồi ghi đè tại chỗ => *random I/O*.
//! * **LSM tree**: ghi vào bộ nhớ (memtable), đầy thì flush xuống đĩa thành
//!   1 file đã sắp xếp (SSTable) bằng *sequential I/O*. Về sau gộp (compaction).
//!   - Ghi: rất nhanh (chỉ append).
//!   - Đọc: có thể phải tìm qua nhiều SSTable => *read amplification*.
//!
//! Demo này đếm số "thao tác I/O" để thấy sự đánh đổi, không đo thời gian thật.

use std::collections::BTreeMap;
use sysdesign::banner;

/// LSM tối giản: 1 memtable + danh sách SSTable (mới nhất ở cuối).
struct Lsm {
    memtable: BTreeMap<u32, u32>,
    sstables: Vec<BTreeMap<u32, u32>>, // mỗi map đại diện cho 1 file đã sort
    memtable_limit: usize,
    seq_writes: usize,   // số lần ghi tuần tự (flush)
    table_probes: usize, // số SSTable phải mở khi đọc
}

impl Lsm {
    fn new(limit: usize) -> Self {
        Lsm {
            memtable: BTreeMap::new(),
            sstables: vec![],
            memtable_limit: limit,
            seq_writes: 0,
            table_probes: 0,
        }
    }

    fn put(&mut self, k: u32, v: u32) {
        self.memtable.insert(k, v); // ghi vào RAM: gần như miễn phí
        if self.memtable.len() >= self.memtable_limit {
            // Flush: cả memtable đã sorted => ghi 1 mạch xuống đĩa.
            let full = std::mem::take(&mut self.memtable);
            self.sstables.push(full);
            self.seq_writes += 1;
        }
    }

    fn get(&mut self, k: u32) -> Option<u32> {
        if let Some(v) = self.memtable.get(&k) {
            return Some(*v);
        }
        // Tìm từ SSTable mới nhất về cũ nhất; mỗi lần mở 1 file là 1 I/O.
        for t in self.sstables.iter().rev() {
            self.table_probes += 1;
            if let Some(v) = t.get(&k) {
                return Some(*v);
            }
        }
        None
    }
}

fn main() {
    banner("B-tree vs LSM");
    let n: u32 = 10_000;

    // --- B-tree: mỗi lần insert ~ 1 lần ghi đè page ngẫu nhiên trên đĩa ---
    let mut btree = BTreeMap::new();
    let mut btree_random_writes = 0;
    for i in 0..n {
        // key "xáo trộn" để mô phỏng ghi ngẫu nhiên
        btree.insert(i.wrapping_mul(2_654_435_761) % 1_000_003, i);
        btree_random_writes += 1; // mỗi insert = 1 random page write
    }

    // --- LSM: gom 1000 key rồi flush 1 lần ---
    let mut lsm = Lsm::new(1000);
    for i in 0..n {
        lsm.put(i.wrapping_mul(2_654_435_761) % 1_000_003, i);
    }

    println!("Ghi {n} key:");
    println!("  B-tree : {btree_random_writes} lần ghi ngẫu nhiên (random I/O)");
    println!(
        "  LSM    : {} lần flush tuần tự (sequential I/O)",
        lsm.seq_writes
    );

    // --- Đọc: B-tree luôn ~1 lookup; LSM có thể dò qua nhiều SSTable ---
    let mut found = 0;
    for i in 0..1000u32 {
        if lsm.get(i.wrapping_mul(2_654_435_761) % 1_000_003).is_some() {
            found += 1;
        }
    }
    println!("\nĐọc 1000 key (tìm thấy {found}):");
    println!("  B-tree : ~1000 lookup (mỗi lookup đi 1 đường root -> leaf)");
    println!(
        "  LSM    : {} lần mở SSTable (trung bình {:.1}/lookup)",
        lsm.table_probes,
        lsm.table_probes as f64 / 1000.0
    );
    println!("\n=> LSM ghi rẻ hơn nhiều nhưng đọc tốn hơn. Thực tế LSM dùng");
    println!("   Bloom filter + compaction để giảm chi phí đọc (RocksDB, Cassandra).");
}
