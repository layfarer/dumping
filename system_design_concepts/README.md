# sysdesign – 25 khái niệm system design bằng Rust

Mỗi concept trong post "25 fundamental concepts" là **một binary** trong `src/bin/`.
Chỉ dùng thư viện chuẩn (không có crate ngoài). Mọi demo đều xác định (seed cố định),
chạy lại sẽ ra cùng kết quả. Mở file `.rs` và đọc doc comment `//!` ở đầu file trước.

## Cách chạy

```bash
cargo run --release --bin c05_consistent_hashing   # chạy 1 demo
./run_all.sh                                       # chạy cả 25 demo
```

## Danh sách

| Nhóm | Bin | Concept |
|------|-----|---------|
| **Data & storage** | `c01_btree_vs_lsm` | B-tree vs LSM: đọc nhanh vs ghi nhanh |
| | `c02_replication_modes` | Leader-follower, multi-leader, leaderless |
| | `c03_replication_lag` | Replication lag & read-your-writes |
| | `c04_shard_keys` | Hot key làm lệch shard, key salting |
| | `c05_consistent_hashing` | Thêm server chỉ di chuyển ~1/N key |
| **Consistency** | `c06_isolation_levels` | Lost update, optimistic locking (CAS) |
| | `c07_quorums` | Vì sao R + W > N |
| | `c08_raft_election` | Bầu leader Raft, vì sao 3 hoặc 5 node |
| | `c09_clock_skew` | Lệch đồng hồ, Lamport clock |
| | `c10_saga_vs_2pc` | Saga (compensation) vs 2PC |
| **Failure handling** | `c11_retries_backoff` | Backoff + jitter + retry budget |
| | `c12_idempotency_keys` | Retry an toàn cho thanh toán |
| | `c13_circuit_breaker_bulkhead` | Cầu dao & vách ngăn |
| | `c14_load_shedding` | Bỏ việc phụ để cứu việc chính |
| | `c15_fencing_tokens` | Chặn leader cũ ghi đè |
| **Messaging** | `c16_at_least_once_dedupe` | "Exactly once" = at-least-once + dedupe |
| | `c17_ordering_per_partition` | Thứ tự theo partition, không toàn cục |
| | `c18_backpressure` | Consumer lag & backpressure |
| | `c19_outbox_pattern` | Lưu DB + phát event không mất cái nào |
| | `c20_dead_letter_queue` | Poison message & DLQ |
| **Scale** | `c21_cache_stampede` | Hot key hết hạn, single-flight |
| | `c22_rate_limiting` | Token bucket vs sliding window |
| | `c23_tail_latency` | Fan-out 100 server, p99 thành p50, hedging |
| | `c24_back_of_envelope` | Tính nhẩm QPS/băng thông/dung lượng (nhận tham số CLI) |
| | `c25_slo_error_budget` | SLO, error budget, burn rate alert |

`src/lib.rs` chứa helper dùng chung (RNG có seed, hash FNV-1a, percentile).
Lưu ý: đây là mô phỏng để *hiểu bản chất*, không phải code production.
