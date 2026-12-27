# ddia-notes: hiểu DDIA qua code

Rust demos following **Designing Data-Intensive Applications** by Martin Kleppmann (O'Reilly Media, 2017).

Mỗi demo làm lộ ra **một ý cốt lõi** của một chương.
Không có dependency nào, chỉ dùng `std`. Mỗi file chạy được độc lập, ngắn, in ra kết quả để bạn quan sát.

```bash
cargo run -q --bin ch03_lsm
# hoặc chạy hết:
for f in src/bin/*.rs; do echo "=== $f"; cargo run -q --bin "$(basename "$f" .rs)"; done
```

> Số chương ở đây theo bản 1 (2017). Nếu bạn đọc bản mới hơn thì số chương có thể lệch, hãy tìm theo tên concept.
> Các demo là **mô phỏng đơn giản hoá** để thấy ý tưởng, không phải implementation dùng được thật.

## 1. Big picture

```
 PART I  Foundations (1 máy)        PART II  Distributed data (nhiều máy)     PART III  Derived data
 ───────────────────────────        ──────────────────────────────────────     ──────────────────────
 1  Reliable/Scalable/Maintainable  5  Replication   = COPY dữ liệu            10 Batch processing
 2  Data models, query languages    6  Partitioning  = CHIA dữ liệu            11 Stream processing
 3  Storage engines                 7  Transactions                            12 Tương lai: log là
 4  Encoding & evolution            8  Trouble: network, clock, partial fail      source of truth
                                    9  Consistency & consensus
```

Cả cuốn trả lời 3 câu hỏi nối tiếp nhau:

1. **Một máy**: lưu dữ liệu thế nào để ghi/đọc nhanh, và đổi schema thế nào mà không vỡ? (Part I)
2. **Nhiều máy**: copy và chia dữ liệu ra thì cái gì sẽ sai, và đánh đổi gì để nó đúng? (Part II)
3. **Nhiều hệ thống**: nhiều database/cache/index cùng chứa "một" dữ liệu thì giữ đồng bộ bằng cách nào? (Part III)

Ý tưởng xuyên suốt: **không có silver bullet, mọi thứ là trade-off**. Đọc mỗi chương, hãy luôn hỏi "đang đổi cái gì lấy cái gì?".

## 2. Chương nào, demo nào, quan sát gì

| Ch | Concept cốt lõi | Demo | Quan sát |
|---|---|---|---|
| 1 | **Percentile > average**, tail latency amplification | `ch01_percentiles` | Mean trông ổn nhưng p99 cực tệ; request gọi 50 backend thì ~64% bị dính slow call. |
| 3 | **LSM-tree**: ghi append-only vào memtable → flush thành sorted segment, đọc phải tìm nhiều nơi, compaction dọn dẹp | `ch03_lsm` | Số "places checked" tăng với key cũ/không tồn tại, giảm sau `compact()`; delete = tombstone. |
| 4 | **Schema evolution**: field tag thay vì field name → backward + forward compatibility | `ch04_encoding` | Code mới đọc data cũ (field thiếu → default), code cũ đọc data mới (field lạ → bỏ qua). |
| 5 | **Replication lag**: async follower làm read đi lùi thời gian | `ch05_replication` | Không thấy write của chính mình, đọc 2 lần ra 2 kết quả khác nhau; read-your-writes sửa được. |
| 6 | **Partitioning**: `hash % N` vs **consistent hashing** | `ch06_partitioning` | Thêm 1 node: ~80% key phải di chuyển với `% N`, chỉ ~20% với hash ring. |
| 7 | **Transactions**: lost update, **write skew**, snapshot isolation vs serializable | `ch07_transactions` | Compare-and-set chặn lost update; snapshot isolation vẫn để write skew phá invariant, serializable thì không. |
| 8 | **Unreliable clocks**: wall-clock không order được event giữa các máy; Lamport clock | `ch08_clocks` | LWW với clock lệch làm mất write *sau hơn*; Lamport clock tôn trọng causality. |
| 9 | **Quorum**: `w + r > n` thì read luôn giao với write mới nhất | `ch09_quorum` | Vét cạn mọi tổ hợp: `w + r > n` → 0 stale read; ngược lại có stale read (ví dụ n=3,w=1,r=1: 6/9). |
| 11 | **Derived data**: log là source of truth, mọi view là hàm fold trên log | `ch11_event_log` | View cập nhật incremental == view rebuild từ đầu; view mới (history) dựng được từ log cũ. |

## 3. Các trade-off cần nhớ

| Bạn muốn | Bạn phải trả |
|---|---|
| Ghi nhanh (LSM, append-only) | Đọc chậm hơn (nhiều segment), tốn compaction |
| Replication async (latency thấp, chịu lỗi tốt) | Replication lag → stale read, mất write nếu leader chết trước khi replicate |
| Quorum lớn (nhất quán hơn) | Cần nhiều node sống, latency cao hơn |
| Isolation mạnh (serializable) | Throughput thấp hơn, nhiều abort/retry |
| Partition (scale ngang) | Query/transaction xuyên partition phức tạp, hot spot |
| Tách derived views khỏi log | Eventually consistent giữa các view |

## 4. Cách dùng cùng cuốn sách

1. Đọc chương, chạy demo tương ứng **trước**, quan sát output.
2. Đọc `main()` trước, sau đó mới đọc phần implementation.
3. Sửa tham số để thấy hành vi thay đổi (đổi `MEMTABLE_LIMIT`, `VNODES`, `(n, w, r)`, độ lệch clock, ...).

## 5. Bài tập mở rộng (khi muốn đào sâu)

- **ch03**: thêm Bloom filter để `get(zzz)` không phải check mọi segment; thêm write-ahead log (WAL) để chống mất memtable khi crash.
- **ch04**: thêm field mới (tag 4) và thử đổi kiểu một field cũ, xem cái gì vỡ.
- **ch05/08**: cài **version vector** để phát hiện hai write concurrent thay vì LWW.
- **ch07**: thêm một loại anomaly khác (phantom, read skew).
- **ch09**: cài **Raft** leader election đơn giản. Đây là phần chưa có demo.
- **ch10**: word-count kiểu MapReduce (map → shuffle by key → reduce). Đây cũng chưa có demo.

## Cấu trúc project

```
.
├── Cargo.toml
└── src/bin/
    ├── ch01_percentiles.rs
    ├── ch03_lsm.rs
    ├── ch04_encoding.rs
    ├── ch05_replication.rs
    ├── ch06_partitioning.rs
    ├── ch07_transactions.rs
    ├── ch08_clocks.rs
    ├── ch09_quorum.rs
    └── ch11_event_log.rs
```
