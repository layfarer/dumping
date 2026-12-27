# concurrency-models

Mini project đi qua các concurrency model phổ biến bằng Rust, chỉ dùng `std`. Project đi cặp với `async-stack`.

## Chạy thử

```sh
cargo run --bin l1_threads        # fork-join, data parallelism
cargo run --bin l2_shared_state   # Mutex + Condvar
cargo run --bin l3_atomics        # atomics, memory ordering
cargo run --bin l4_channels       # CSP pipeline, backpressure
cargo run --bin l5_actor          # actor model
cargo run --bin l6_pool           # work-stealing thread pool (M:N tasks)
cargo run --bin l7_deadlock       # lock ordering
cargo test
```

## 0. Concurrency và parallelism

```text
 Concurrency: many tasks in progress          Parallelism: many tasks at the same instant

 core 0 │ A A B B A C C B                     core 0 │ A A A A A A
                                              core 1 │ B B B B B B
                                              core 2 │ C C C C C C
```

## 1. Bản đồ các model

```text
                          CONCURRENCY
                               │
        ┌──────────────────────┼───────────────────────┐
        ▼                      ▼                       ▼
  HOW TO RUN              HOW TO TALK            HOW TO SPLIT WORK
  ├─ OS threads   (l1)    ├─ shared memory       ├─ data parallelism (l1)
  ├─ thread pool  (l6)    │   ├─ locks    (l2)   ├─ pipeline         (l4)
  └─ async tasks          │   └─ atomics  (l3)   └─ task parallelism (l6)
     (async-stack)        └─ message passing
                              ├─ CSP      (l4)
                              └─ actor    (l5)
```

Ba câu hỏi này độc lập với nhau. Ví dụ Tokio dùng async task trên thread pool, và có thể giao tiếp bằng cả channel lẫn lock.

## 2. Thread và memory (l1)

```text
 PROCESS
 ┌──────────────────────────────────────────────────┐
 │  code    globals    heap         <- shared       │
 │  ┌───────────┐  ┌───────────┐  ┌───────────┐     │
 │  │ thread 1  │  │ thread 2  │  │ thread 3  │     │
 │  │ stack, PC │  │ stack, PC │  │ stack, PC │     │
 │  └───────────┘  └───────────┘  └───────────┘     │
 └──────────────────────────────────────────────────┘

 fork-join (thread::scope)
            ┌──▶ sum(chunk 1) ──┐
 main ──────┼──▶ sum(chunk 2) ──┼──▶ total
            └──▶ sum(chunk 3) ──┘
           fork                join
```

## 3. Shared memory với lock (l2)

```text
 data race without a lock (x = x + 1, x starts at 0)

 T1: load 0 ─────────── add ── store 1
 T2:       load 0 ── add ── store 1          result 1, expected 2
```

Safe Rust chặn data race ngay lúc compile. Nó **không** chặn race condition về logic hay deadlock.

```text
 bounded queue

 producer ──push──▶ ┌────┬────┐ ──pop──▶ consumer
                    │ 2  │ 1  │
                    └────┴────┘
   full  : producer sleeps on not_full
   empty : consumer sleeps on not_empty

 Condvar::wait_while
   lock ─▶ condition true? ─▶ unlock + sleep ─▶ wake ─▶ lock ─▶ check again
```

## 4. Atomics và memory ordering (l3)

```text
 writer thread                        reader thread
 ─────────────                        ─────────────
 data.store(42, Relaxed)
 ready.store(true, Release) ───┐
                               └────▶ ready.load(Acquire) == true
                     happens-before   data.load(Relaxed)  == 42
```

| Ordering | Đảm bảo |
|---|---|
| `Relaxed` | Chỉ atomicity, không sắp thứ tự các memory access khác |
| `Release` (store) | Những gì ghi trước đó được công bố |
| `Acquire` (load) | Thấy được những gì phía `Release` đã công bố |
| `SeqCst` | Thêm một thứ tự toàn cục chung cho các thao tác `SeqCst` |

Chạy đúng trên x86 chưa chứng minh ordering đúng, vì ARM cho phép reorder nhiều hơn.

## 5. CSP pipeline (l4)

```text
 ┌─────────┐   chan(2)   ┌─────────┐   chan(2)   ┌─────────┐
 │ produce │ ─▶ [ ][ ] ─▶│ square  │ ─▶ [ ][ ] ─▶│  print  │
 └─────────┘             └─────────┘             └─────────┘

 slow consumer ──▶ channel full ──▶ send blocks ──▶ producer slows down
                              (backpressure)

 shutdown: drop sender ──▶ receiver loop ends ──▶ next stage drops its sender
```

## 6. Actor (l5)

```text
 client 1 ──Deposit──┐
 client 2 ──Deposit──┤     mailbox              actor thread
 client 3 ──Withdraw─┼──▶ [m4|m3|m2|m1] ──▶ ┌────────────────┐
 client 4 ──Balance──┘                      │ balance (owned)│
                                            └───────┬────────┘
      client ◀────────────── reply channel ─────────┘
```

Actor xử lý từng message một nên state không cần lock. CSP nhấn vào **channel**, actor nhấn vào **thực thể sở hữu state và mailbox**.

## 7. Work-stealing thread pool (l6)

```text
 execute() ── round robin ──┐
          ┌─────────────────┼─────────────────┐
          ▼                 ▼                 ▼
     deque 0           deque 1           deque 2
     [j][j][j]         [ ]               [j]
      ▲     ▲           │
      │     └ pop_back  │  empty
      │       (owner)   │
      └── pop_front ────┘  worker 1 steals

 idle worker: Condvar sleep while queued == 0
 shutdown   : closed = true -> drain all jobs -> join
```

| Threading model | Mapping | Ví dụ |
|---|---|---|
| 1:1 | 1 thread ngôn ngữ = 1 OS thread | Rust `std::thread` |
| N:1 | Nhiều task trên 1 OS thread | Event loop một thread |
| M:N | M task trên N OS thread | Goroutine, Tokio multi-thread |

Pool này dùng `Mutex` cho dễ đọc. Runtime thật thường dùng deque tối ưu hơn.

## 8. Deadlock (l7)

```text
 wait cycle                               lock ordering (lower id first)

 T1 ── holds A ── wants B                 T1: lock A ─▶ lock B ─▶ unlock
        ▲                │                T2: lock A (waits) ...... lock B
        │                ▼
 T2 ── wants A ── holds B
```

Deadlock cần đủ 4 điều kiện: mutual exclusion, hold and wait, no preemption, circular wait. Lock ordering phá điều kiện cuối.

## 9. `Send` và `Sync`

```text
 Send : ownership of T may move to another thread
 Sync : &T may be shared between threads   (T: Sync  <=>  &T: Send)
```

| Type | `Send` | `Sync` |
|---|---|---|
| `u64`, `String` | Có | Có |
| `Cell<T>` (với `T: Send`) | Có | Không |
| `Rc<T>` | Không | Không |
| `Arc<Mutex<T>>` (với `T: Send`) | Có | Có |
| `MutexGuard<'_, T>` (với `T: Sync`) | Không | Có |

Thử thêm đoạn sau vào một bài để xem compiler báo lỗi:

```rust
let rc = std::rc::Rc::new(1);
std::thread::spawn(move || println!("{rc}")); // error: `Rc<i32>` cannot be sent
```

## 10. Chọn model nào

| Tình huống | Gợi ý |
|---|---|
| CPU-bound, chia nhỏ được | Data parallelism (thực tế thường dùng `rayon`) |
| Rất nhiều I/O đang chờ | Async |
| State nhỏ, critical section ngắn | `Mutex` / `RwLock` |
| Counter, flag | Atomics |
| Xử lý theo nhiều giai đoạn | Pipeline với bounded channel |
| State phức tạp, một chủ sở hữu | Actor |

## Bài tập

1. Bỏ lock ordering trong `l7` và xem chương trình treo.
2. Cho `l6` nhiều worker hơn và so sánh số task mỗi worker.
3. Tự viết spinlock bằng `AtomicBool` với `Acquire` / `Release`.
4. Thêm `RwLock` vào `l2` cho trường hợp đọc nhiều, ghi ít.
