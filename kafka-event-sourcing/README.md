# kafka-event-sourcing 📜

Project nhỏ để hiểu **Event Sourcing** (+ CQRS) và vai trò của **Kafka** làm event log. Domain: tài khoản ngân hàng.

## Big picture

```
 WRITE side                                         READ side
 ──────────                                         ─────────
 command ("withdraw 50")                           ┌─────────────────────────────┐
    │ 1. đọc lịch sử của account                   │ projection (consumer group) │
    │ 2. dựng state = fold(events)                 │ events ──fold──► read model │
    │ 3. decide: hợp lệ? (đủ tiền?)                │ (balance từng account)      │
    ▼ 4. append event                              └───────────▲─────────────────┘
┌─────────────────────────────────────────────────────────────┐│
│ KAFKA topic "account-events"  (append-only log)             ││ đọc từ đầu / từ offset đã commit
│  partition 0: Opened(acc-A) Deposited(acc-A) ...            ├┘
│  partition 1: Opened(acc-B) Withdrawn(acc-B) ...            │  key = account_id
│  partition 2: ...                                           │  → cùng account, cùng partition, đúng thứ tự
└─────────────────────────────────────────────────────────────┘
```

## Core concepts

**1. Lưu SỰ KIỆN, không lưu TRẠNG THÁI.**
CRUD lưu "balance = 70" và ghi đè. Event sourcing lưu `Opened, Deposited(100), Withdrawn(30)`. Balance = `fold(apply, events)`. Log là **source of truth**; state chỉ là kết quả suy ra.

**2. Command ≠ Event.**
- *Command* = ý định, ở thì tương lai, **có thể bị từ chối** ("rút 500" khi có 70).
- *Event* = sự thật đã xảy ra, thì quá khứ, **bất biến**, không bao giờ bị sửa/xóa.
- `decide(state, command) → event` có validate. `apply(state, event) → state` thì **không** validate (đã xảy ra rồi). Xem `domain.rs`: chỉ ~50 dòng và không biết gì về Kafka.

**3. Kafka = log có thứ tự, đọc lại được.**
- Append-only; mỗi event có địa chỉ `(partition, offset)` cố định.
- Consumer **không xóa** message khi đọc, chỉ nhớ offset của mình → nhiều consumer đọc độc lập, và đọc lại từ đầu bất cứ lúc nào.
- **Key = account_id** → cùng account vào cùng partition → thứ tự event của account được đảm bảo. Giữa các account khác nhau thì không có thứ tự toàn cục (và không cần).

**4. CQRS: tách ghi và đọc.**
Ghi qua command → event. Đọc qua **projection**: consumer biến event thành *read model* tối ưu cho truy vấn (ở đây là `HashMap`; thực tế là Postgres/Elasticsearch/Redis). Muốn một view mới? Tạo consumer group mới, replay log từ đầu — không đụng gì phía ghi.

**5. Delivery & idempotency.**
Projection commit offset định kỳ → crash có thể xử lý lại vài event cuối (*at-least-once*). Projection nên **idempotent** (hoặc lưu offset cùng transaction với view). Producer bật `enable.idempotence` để retry không tạo event trùng.

**6. Sự thật phũ phàng: Kafka không phải event store hoàn chỉnh.**
Lab này cố ý để lộ vài chỗ yếu:
- Không có "đọc theo key" → `load_events` phải **quét cả topic** để rehydrate. Thực tế: snapshot, hoặc state store (Kafka Streams), hoặc event store chuyên dụng (EventStoreDB, Postgres).
- Không có **optimistic concurrency** (kiểu "append nếu version hiện tại = N"). 2 command đồng thời cho cùng account có thể cùng qua `decide` rồi cùng ghi → rút quá số dư. Cách thường dùng: đảm bảo mỗi account chỉ có **một writer** (single-writer per key, ví dụ qua partition ownership).
- Retention: mặc định Kafka xóa log cũ; event sourcing cần `retention = forever`.
- Kafka mạnh nhất ở vai trò **phân phối event** cho nhiều consumer; nhiều hệ thống dùng DB làm event store rồi publish lên Kafka.

## Chạy

Cần: Docker, Rust, và `cmake` (rdkafka build librdkafka).

```bash
docker compose up -d                       # Kafka KRaft, topic tự tạo 3 partition

# Terminal A: READ side, để chạy sẵn
cargo run -- project

# Terminal B: WRITE side
cargo run -- cmd open acc-A alice
cargo run -- cmd deposit acc-A 100
cargo run -- cmd withdraw acc-A 30
cargo run -- cmd withdraw acc-A 500        # ❌ bị từ chối ở decide(), KHÔNG có event nào được ghi
cargo run -- cmd open acc-B bob
cargo run -- history acc-A
```

## Thí nghiệm

1. **Command bị từ chối vs event**: `withdraw 500` fail → log không có gì thêm. Rejection không phải event.
2. **Nhìn log thô**:
   ```bash
   docker compose exec kafka /opt/kafka/bin/kafka-console-consumer.sh \
     --bootstrap-server localhost:9092 --topic account-events \
     --from-beginning --property print.key=true --property print.partition=true
   ```
   Thấy rõ: key, partition, JSON event.
3. **Partition & thứ tự**: tạo vài account (acc-A, acc-B, acc-C…) → xem cột `p0/p1/p2` ở projection; cùng account luôn cùng partition.
4. **Resume theo offset**: Ctrl-C projection, ghi thêm vài event, chạy lại → tiếp tục từ chỗ đã commit (có thể xử lý lại 1-2 event cuối: at-least-once).
5. **Replay = dựng view mới từ số 0**: `GROUP=view-v2 cargo run -- project` → group mới đọc lại toàn bộ log. Đây là cách thêm/sửa read model mà không migrate dữ liệu.
6. **Time travel / audit**: `cargo run -- history acc-A` in state sau từng event.
7. **Bẫy concurrency**: chạy 2 lệnh `withdraw` gần như đồng thời (`... & ... &`) với số dư vừa đủ cho 1 lệnh → có thể cả hai cùng qua. Đó là lý do cần optimistic concurrency / single writer.

## Cấu trúc
```
src/domain.rs   Command, Event, Account: decide / apply / replay (thuần, không Kafka)
src/log.rs      Kafka: append (producer) + load_events (rehydrate bằng cách quét log)
src/main.rs     cmd (write side) · history · project (read side / CQRS)
compose.yaml    Kafka KRaft 1 node
```
