# async-stack

Một async runtime mini viết bằng Rust để nhìn thấy toàn bộ stack, từ `async/await` xuống tới `epoll`. Dependency duy nhất là `mio` (dùng `epoll` trên Linux, `kqueue` trên macOS).

## Chạy thử

```sh
cargo run --bin l1_future          # Future and poll, no runtime
cargo run --bin l2_state_machine   # async fn vs hand-written state machine
cargo run --bin l3_readiness       # OS readiness events, no async
cargo run --bin l4_runtime         # full stack echo server + 3 clients
cargo test
```

Nên đọc theo thứ tự `l1` → `l4`, sau đó đọc `src/`.

## 1. Bản đồ các layer

```text
  LAYER                                         FILE IN THIS PROJECT
 ┌───────────────────────────────────────────┐
 │ APPLICATION    async fn echo() / .await   │  src/bin/l4_runtime.rs
 ├───────────────────────────────────────────┤
 │ COMPILER       state machine (coroutine)  │  src/bin/l2_state_machine.rs
 ├───────────────────────────────────────────┤
 │ INTERFACE      Future, Poll, Waker, Pin   │  std (src/bin/l1_future.rs)
 ├───────────────────────────────────────────┤
 │ LEAF FUTURES   read, write, accept, sleep │  src/net.rs, src/time.rs
 ├───────────────────────────────────────────┤
 │ EXECUTOR       tasks + ready queue        │  src/executor.rs
 ├───────────────────────────────────────────┤
 │ REACTOR        Token -> Waker, timers     │  src/reactor.rs
 ╞═══════════════════════════════════════════╡
 │ SYSCALL        epoll / kqueue             │  mio (src/bin/l3_readiness.rs)
 ├───────────────────────────────────────────┤
 │ KERNEL         socket buffers, TCP/IP     │
 ├───────────────────────────────────────────┤
 │ HARDWARE       NIC, interrupts            │
 └───────────────────────────────────────────┘
         above the double line: user space
         below the double line: kernel space and hardware
```

`Promise` không xuất hiện trong Rust. Vai trò "đầu ghi kết quả" của nó gần giống `JoinState` trong `executor.rs`: task ghi `output` rồi gọi `wake`, còn `JoinHandle` là đầu đọc.

## 2. Toàn cảnh runtime

```text
                         Runtime::block_on
 ┌──────────────────────────── EXECUTOR ─────────────────────────────┐
 │                                                                   │
 │   ready queue (VecDeque<Arc<Task>>)                               │
 │   ┌────────┬────────┬────────┐        Task                        │
 │   │ task A │ task C │  ...   │──pop──▶┌────────────────────────┐  │
 │   └────────┴────────┴────────┘        │ future: Pin<Box<dyn..>>│  │
 │        ▲                              │ queued: AtomicBool     │  │
 │        │ push                         └───────────┬────────────┘  │
 │        │                                          │ poll(cx)      │
 └────────┼──────────────────────────────────────────┼───────────────┘
          │                                          ▼
          │                                 ┌─────────────────┐
          │                                 │   LEAF FUTURE   │
          │                                 │ try syscall     │
          │                                 │ WouldBlock?     │
          │                                 └────────┬────────┘
          │                                          │ set_io_waker
          │                                          ▼ set_timer
 ┌────────┼───────────────────── REACTOR ────────────────────────────┐
 │        │              io:     Token -> { read, write } Waker      │
 │   waker.wake() ◀───── timers: (Instant, id) -> Waker              │
 │                              ▲                                    │
 └──────────────────────────────┼────────────────────────────────────┘
                                │ epoll_wait returns ready events
                       ┌────────┴────────┐
                       │     KERNEL      │
                       └─────────────────┘
```

## 3. Một vòng lặp của `block_on`

```text
        ┌──────────────────────────────┐
   ┌───▶│ main future woken?  poll it  │──── Ready ───▶ return output
   │    └──────────────┬───────────────┘
   │                   ▼
   │    ┌──────────────────────────────┐
   │    │ take the current batch       │  tasks woken during this batch
   │    │ poll each task once          │  wait for the next turn
   │    └──────────────┬───────────────┘
   │                   ▼
   │    ┌──────────────────────────────┐
   │    │ reactor.wait(has_work)       │
   │    │   has_work : timeout = 0     │
   │    │   idle     : next timer      │  <-- the thread sleeps here
   │    │   no timer : block forever   │
   │    └──────────────┬───────────────┘
   │                   ▼
   │    ┌──────────────────────────────┐
   └────│ wake I/O and expired timers  │
        └──────────────────────────────┘
```

## 4. Vòng đời của một lần `read().await`

```text
 task            leaf future         reactor              kernel
  │                   │                  │                   │
  │──poll───────────▶ │                  │                   │
  │                   │──read()────────────────────────────▶ │
  │                   │◀───────────────────────── EWOULDBLOCK│
  │                   │──set_io_waker──▶ │                   │
  │◀──Pending─────────│                  │                   │
  .                   .                  │──epoll_wait─────▶ │
  .   (thread runs other tasks or sleeps).                   │ <-- packet
  .                   .                  │◀────readable──────│
  │◀─────────────────── wake() ──────────│                   │
  │──poll───────────▶ │                  │                   │
  │                   │──read()────────────────────────────▶ │
  │                   │◀──────────────────────────── n bytes │
  │◀──Ready(Ok(n))────│                  │                   │
```

`epoll` chỉ báo là `fd` đã **sẵn sàng**. Việc `read` vẫn do user space tự làm. Đó là readiness-based model.

`mio` dùng edge-triggered mode, nên luôn phải thử syscall trước và chỉ ngủ khi gặp `WouldBlock`.

## 5. `async fn` thành state machine

```rust
async fn add_sugar(a: u32, b: u32) -> u32 {
    YieldNow::default().await; // suspension point 1
    let sum = a + b;
    YieldNow::default().await; // suspension point 2
    sum * 10
}
```

```text
              poll                  poll                    poll
 ┌───────┐          ┌─────────────┐        ┌─────────────┐        ┌──────┐
 │ Start │ ───────▶ │ First       │ ─────▶ │ Second      │ ─────▶ │ Done │
 │ a, b  │          │ a, b, fut   │        │ sum, fut    │        │      │
 └───────┘          └──────┬──────┘        └──────┬──────┘        └──────┘
                           │ ▲                    │ ▲
                           └─┘ Pending            └─┘ Pending
                                                            returns Ready(30)
```

`a` và `b` biến mất ở state `Second` vì không còn được dùng. Chỉ `sum` cần sống qua `.await`.

```text
 memory of one future (enum, not a call stack)
 ┌─────┬──────────────────────────────┐
 │ tag │ payload of the current state │   size is about the largest state
 └─────┴──────────────────────────────┘
```

`l2_state_machine` in ra size của cả hai phiên bản. Hai con số có thể khác nhau vì layout do compiler quyết định.

## 6. Future lồng nhau: cây poll

```text
 Task (the only thing the executor knows)
 └── echo()                      state machine
     ├── stream.read().await     state machine
     │   └── perform()           state machine
     │       └── poll_fn         leaf: talks to the reactor
     └── stream.write_all().await
         └── perform()
             └── poll_fn         leaf

 poll    goes DOWN the tree
 Pending goes UP the tree
 wake    goes straight to the TASK, then poll walks down again
```

## 7. Vì sao cần `Pin`

```text
 future at address 0x1000                after a move to 0x2000
 ┌──────────────────────────┐            ┌──────────────────────────┐
 │ buf: [u8; 64]  ◀──┐      │            │ buf: [u8; 64]            │
 │ slice: &[u8] ─────┘      │    ──▶     │ slice: &[u8] ──▶ 0x1000  │  dangling!
 └──────────────────────────┘            └──────────────────────────┘
```

State machine do `async` sinh ra có thể tự tham chiếu như trên. `Pin` là lời hứa rằng nó sẽ không bị move sau lần `poll` đầu tiên. `AddMachine` viết tay không tự tham chiếu nên là `Unpin`.

## 8. Vòng đời của task

```text
 spawn
   │
   ▼
 ┌────────┐  executor picks it   ┌─────────┐   Ready    ┌───────────┐
 │ QUEUED │ ───────────────────▶ │ RUNNING │ ─────────▶ │ COMPLETED │
 └────────┘                      └────┬────┘            └───────────┘
      ▲                               │ Pending
      │            wake()        ┌────▼────┐
      └───────────────────────── │ WAITING │
                                 └─────────┘
```

`queued: AtomicBool` đảm bảo một task không nằm trong queue hai lần dù bị `wake` nhiều lần.

## 9. Cancellation = drop

```text
 timeout(100ms, sleep(60s))
   ├── future: sleep(60s)   ── still Pending
   └── timer : sleep(100ms) ── Ready first
                  │
                  ▼
        both are dropped ──▶ Sleep::drop ──▶ reactor.cancel_timer()
```

Socket cũng vậy: `Async::drop` gọi `deregister` để xóa `fd` khỏi `epoll`.

## 10. So với Tokio

| Thành phần | Project này | Tokio |
|---|---|---|
| Executor | 1 thread, 1 queue | Multi-thread, work-stealing |
| Reactor | `mio` + `HashMap` | `mio` + slab |
| Timer | `BTreeMap` | Hierarchical timer wheel |
| Blocking work | Không hỗ trợ | `spawn_blocking` |
| Fairness | Chạy theo batch | Cooperative budget |
| Cancel task | Không có | `abort()` |

## Giới hạn (cố ý để code ngắn)

- Một task `panic` sẽ làm sập cả `block_on`.
- Task còn pending khi `block_on` kết thúc không được dọn dẹp.
- Task có thể giữ tham chiếu vòng tới queue, nên chỉ phù hợp để học.
- Chỉ có TCP và timer.

## Bài tập

1. Thêm `println!` vào `Task::run` và `Reactor::wait` để xem thứ tự sự kiện.
2. Thay `sleep` bằng `std::thread::sleep` trong `client` và quan sát cả runtime bị đứng.
3. Viết `yield_now()` và `join2(a, b)`.
4. Thêm `JoinHandle::abort()`.
5. Chạy `strace -f target/debug/l4_runtime` trên Linux và tìm `epoll_wait`.
