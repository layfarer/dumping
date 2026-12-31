#set document(title: "Concurrency và Futex")
#set page(paper: "a4", margin: (x: 2.1cm, y: 2.2cm), numbering: "1")
#set text(lang: "vi", size: 10.5pt)
#set par(justify: true, leading: 0.68em)
#set heading(numbering: "1.1")
#show heading: set text(fill: black)
#show heading.where(level: 1): it => { pagebreak(weak: true)
  block(below: 1em, text(size: 17pt, it)) }
#show heading.where(level: 2): it => block(above: 1.4em, below: 0.8em, text(size: 13pt, it))
#show heading.where(level: 3): it => block(above: 1.1em, below: 0.6em, text(size: 11pt, it))
#set table(stroke: 0.5pt + luma(150), inset: 6pt)
#show table: set par(justify: false)
#show table.cell.where(y: 0): strong
#show raw.where(block: true): it => block(width: 100%, inset: (left: 12pt, y: 5pt), stroke: (left: 1.5pt + luma(150)), text(size: 9pt, it))

#let note(title, body) = block(width: 100%, inset: (left: 12pt, y: 5pt), stroke: (left: 3pt + black), above: 1em, below: 1em)[
  #text(weight: "bold")[#title] \ #body]
#let tb(cols, ..c) = align(center, block(above: 1em, below: 1em, table(columns: cols, align: left, ..c)))
// Color is used only inside figures.
#let cell(body, c, w: 1fr) = box(width: 100%, inset: 6pt, fill: c, stroke: 0.5pt + luma(80), align(center, text(size: 9pt, body)))
#let blue1 = rgb("#cfe2ff")
#let green1 = rgb("#d4efd4")
#let orange1 = rgb("#ffe2bd")
#let red1 = rgb("#ffd0d0")
#let fields(cols, ..items) = grid(columns: cols, ..items)

#let flow(..steps) = stack(spacing: 3pt, ..steps.pos().enumerate().map(((i, s)) => stack(spacing: 3pt,
  if i > 0 { align(center, text(size: 9pt)[↓]) }, box(width: 80%, cell(s.at(0), s.at(1))))))

#align(center)[
  #text(size: 22pt, weight: "bold")[Concurrency và Futex]
  #v(2pt)
  #text(size: 11pt, fill: luma(80))[Đồng bộ giữa các thread trên Linux, từ atomic đến mutex.]
]
#v(8pt)
#{ set text(size: 9pt)
  block(text(size: 13pt, weight: "bold")[Mục lục])
  columns(2, outline(title: none, depth: 2, indent: 1.2em)) }

= Nền tảng concurrency

== Concurrency và parallelism
*Concurrency* là nhiều công việc cùng tiến triển, có thể xen kẽ trên một CPU. *Parallelism* là chúng chạy cùng lúc trên nhiều CPU.

== Process và thread trên Linux
Kernel biểu diễn cả hai bằng `task_struct`. `clone` quyết định phần nào được chia sẻ (memory với `CLONE_VM`, bảng FD với `CLONE_FILES`). Thread cùng process chia sẻ address space, heap và global, nhưng có stack và register riêng. Thư viện pthread của glibc (*NPTL*) dùng mô hình 1:1: mỗi user thread là một kernel task. *Green thread* và async task (ví dụ Tokio) lập lịch ở user space theo mô hình M:N.

== Context switch
Scheduler lưu register của task này và khôi phục task khác. *Voluntary* switch xảy ra khi task tự ngủ. *Involuntary* switch xảy ra khi bị preempt. Chi phí gián tiếp (cache và TLB nguội) thường đáng kể hơn chi phí trực tiếp.

= Race condition

== Data race và race condition
*Data race* là hai thread truy cập cùng vị trí, ít nhất một bên ghi, không có đồng bộ. Trong C, C++ và unsafe Rust đây là *undefined behavior*. *Race condition* rộng hơn: kết quả phụ thuộc thứ tự thực thi. Safe Rust ngăn data race, nhưng không ngăn race condition hay deadlock.

`counter += 1` gồm ba bước load, add, store.

```python
# Both threads start with counter == 0.
a = load(counter)       # Thread A reads 0.
b = load(counter)       # Thread B reads 0.
store(counter, a + 1)   # A writes 1.
store(counter, b + 1)   # B writes 1. One update is lost.
```

*Critical section* là đoạn code cần *mutual exclusion*.

= Atomic và memory ordering

== Atomic operation
*Atomic* là operation không bị thread khác thấy ở trạng thái dở dang. Ví dụ load, store, `fetch_add`, `swap` và *compare-and-swap* (CAS). x86 dùng prefix `lock`. ARM dùng *LL/SC* hoặc instruction LSE.

```python
def compare_and_swap(cell, expected, new):   # Executed atomically by hardware.
    old = cell.value
    if old == expected:
        cell.value = new
    return old

def atomic_max(cell, x):
    old = cell.load()
    while old < x:
        seen = compare_and_swap(cell, old, x)
        if seen == old:
            break
        old = seen                           # Someone else changed it, retry.
```

== Memory ordering
Compiler và CPU được phép sắp xếp lại các truy cập memory. *Memory ordering* giới hạn việc đó.

#tb((auto, 1fr), [Ordering], [Đảm bảo],
 [`Relaxed`], [Chỉ atomicity. Hợp cho counter thống kê.],
 [`Acquire`], [Dùng cho load. Truy cập phía sau không được nổi lên trước.],
 [`Release`], [Dùng cho store. Truy cập phía trước không được trôi xuống sau.],
 [`AcqRel`], [Cả hai, cho read-modify-write.],
 [`SeqCst`], [Thêm một thứ tự chung giữa mọi operation `SeqCst`.])

Khi một Acquire load đọc được giá trị do Release store ghi, ta có quan hệ *happens-before*: mọi thứ viết trước store đều được thread đọc nhìn thấy. x86 có model mạnh (*TSO*) nên có thể che bug mà ARM sẽ bộc lộ.

```python
def producer():
    data.write(42)
    ready.store(True, order="release")   # Publish data.

def consumer():
    while not ready.load(order="acquire"):
        pass
    assert data.read() == 42             # Guaranteed by happens-before.
```

= Công cụ đồng bộ

== Tổng quan
#tb((auto, 1fr, 1fr), [Primitive], [Dùng khi], [Lưu ý],
 [*Mutex*], [Bảo vệ critical section.], [Giữ lock càng ngắn càng tốt.],
 [*RwLock*], [Nhiều reader, ít writer.], [Có thể gây writer starvation.],
 [*Spinlock*], [Chờ rất ngắn, thường trong kernel.], [Phí CPU ở user space nếu chủ lock bị preempt.],
 [*Condition variable*], [Chờ một điều kiện.], [Luôn kiểm tra điều kiện trong loop.],
 [*Semaphore*], [Giới hạn số người dùng tài nguyên.], [Không có owner.],
 [*Barrier*], [Các thread chờ nhau ở một mốc.], [Số thành viên cố định.],
 [*Channel*], [Truyền dữ liệu giữa thread.], [Bounded channel tạo backpressure.])

== Condition variable
`wait` nhả lock và ngủ một cách atomic, rồi lấy lại lock khi thức. *Spurious wakeup* có thể xảy ra.

```python
def consume(queue, lock, not_empty):
    with lock:
        while not queue:          # while, not if.
            not_empty.wait()
        return queue.popleft()

def produce(queue, lock, not_empty, item):
    with lock:
        queue.append(item)
        not_empty.notify()
```

= Futex

== Ý tưởng
*Futex* (fast userspace mutex) là system call để thread *ngủ* và *đánh thức* dựa trên một số nguyên 32 bit trong user memory. Khi không tranh chấp, lock chỉ dùng atomic và không vào kernel. Futex không phải là mutex, nó là vật liệu để xây mutex, condvar, semaphore.

== Operation
- `FUTEX_WAIT`: nếu `*addr == expected` thì ngủ, ngược lại trả `EAGAIN`. Việc so sánh và ngủ là atomic đối với `FUTEX_WAKE`.
- `FUTEX_WAKE`: đánh thức tối đa n waiter.
- `FUTEX_PRIVATE_FLAG`: futex chỉ dùng trong một process, nhanh hơn.
- Mở rộng: `futex_waitv` (5.16) chờ nhiều futex, *PI futex* cho priority inheritance.

Phép so sánh giá trị ngăn *lost wakeup*: nếu owner unlock giữa lúc waiter kiểm tra và lúc đi ngủ, giá trị đã đổi nên waiter không ngủ.

== Kernel làm gì
Kernel không tạo object cho mỗi futex từ trước. Địa chỉ được hash vào một *bucket* chứa *wait queue*.

```python
def futex_wait(addr, expected):
    bucket = hash_table[key_of(addr)]
    with bucket.lock:
        if load(addr) != expected:
            return "EAGAIN"
        bucket.queue.append(current_task)
        current_task.state = "sleeping"
    schedule()                          # Switch to another task.

def futex_wake(addr, n):
    bucket = hash_table[key_of(addr)]
    with bucket.lock:
        for task in bucket.take_waiters(key_of(addr), n):
            wake_up(task)
```

== Mutex ba trạng thái
Thiết kế này theo bài _Futexes Are Tricky_ của Ulrich Drepper. State là `FREE`, `LOCKED` hoặc `CONTENDED`. `unlock` chỉ gọi system call khi có thể có waiter.

#figure(kind: image, caption: [Đường đi của lock.])[#flow(([CAS `FREE` thành `LOCKED`: thành công thì xong], green1),
  ([Thất bại: `swap` thành `CONTENDED`], orange1), ([`FUTEX_WAIT` khi state còn `CONTENDED`], red1), ([Thức dậy và thử `swap` lại], blue1))]

```rust
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicU32, Ordering::*};

const FREE: u32 = 0;
const LOCKED: u32 = 1; // Held, no waiter.
const CONTENDED: u32 = 2; // Held, there may be waiters.

struct Mutex<T> {
    state: AtomicU32,
    value: UnsafeCell<T>,
}

// Safety: the lock gives one thread at a time access to the value.
unsafe impl<T: Send> Sync for Mutex<T> {}

fn futex_wait(a: &AtomicU32, expected: u32) {
    // Sleeps only if *a still equals expected. Spurious returns are fine here.
    unsafe {
        libc::syscall(
            libc::SYS_futex,
            a.as_ptr(),
            libc::FUTEX_WAIT | libc::FUTEX_PRIVATE_FLAG,
            expected,
            std::ptr::null::<libc::timespec>(),
        );
    }
}

fn futex_wake_one(a: &AtomicU32) {
    unsafe {
        libc::syscall(libc::SYS_futex, a.as_ptr(), libc::FUTEX_WAKE | libc::FUTEX_PRIVATE_FLAG, 1);
    }
}

impl<T> Mutex<T> {
    fn new(value: T) -> Self {
        Mutex { state: AtomicU32::new(FREE), value: UnsafeCell::new(value) }
    }

    fn lock(&self) {
        // Fast path: no system call without contention.
        if self.state.compare_exchange(FREE, LOCKED, Acquire, Relaxed).is_ok() {
            return;
        }
        // Slow path: mark as contended, then sleep until it was FREE.
        while self.state.swap(CONTENDED, Acquire) != FREE {
            futex_wait(&self.state, CONTENDED);
        }
    }

    fn unlock(&self) {
        if self.state.swap(FREE, Release) == CONTENDED {
            futex_wake_one(&self.state);
        }
    }

    // A closure keeps the reference from escaping the critical section.
    // If f panics the lock stays held. A real mutex uses a guard with Drop.
    fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        self.lock();
        let r = f(unsafe { &mut *self.value.get() });
        self.unlock();
        r
    }
}

fn main() {
    let counter = Mutex::new(0u64);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..1_000_000 {
                    counter.with(|c| *c += 1);
                }
            });
        }
    });
    let total = counter.with(|c| *c);
    assert_eq!(total, 8_000_000);
    println!("total = {total}");
}
```

Code đã build và chạy đúng 5 lần, nhưng máy thử chỉ có 1 CPU nên đây là bài test yếu. Trong production hãy dùng `std::sync::Mutex`, trên Linux nó cũng dựa trên futex.

= Lỗi và pattern

== Deadlock
Deadlock cần đủ bốn *điều kiện Coffman*: mutual exclusion, hold and wait, no preemption, circular wait. Cách phổ biến nhất là phá circular wait bằng *lock ordering*.

```python
def transfer(a, b, amount):
    first, second = sorted((a, b), key=lambda acc: acc.id)  # Global order.
    with first.lock:
        with second.lock:                                   # Assumes a != b.
            a.balance -= amount
            b.balance += amount
```

== Vấn đề khác
- *Livelock*: các thread liên tục phản ứng với nhau mà không tiến triển.
- *Starvation*: một thread mãi không được phục vụ.
- *Priority inversion*: task ưu tiên cao chờ lock của task thấp, trong khi task trung bình chiếm CPU.
- *ABA problem*: giá trị đổi từ A sang B rồi về A, CAS không nhận ra. Dùng version tag, hazard pointer hoặc epoch.
- *False sharing*: hai biến độc lập cùng cache line.
- *Thundering herd*: đánh thức quá nhiều waiter.

== Lock-free và RCU
*Lock-free* đảm bảo hệ thống luôn có thread tiến triển. *Wait-free* đảm bảo mọi thread xong sau số bước hữu hạn. Lock-free không tự động nhanh hơn. *RCU* (Read-Copy-Update) trong kernel cho reader đọc gần như không tốn phí, writer tạo bản mới, đổi pointer, rồi chờ *grace period* trước khi giải phóng bản cũ.

== Rust
`Send` cho phép chuyển ownership sang thread khác. `Sync` cho phép chia sẻ reference giữa thread. `Arc<Mutex<T>>` là pattern phổ biến. Mutex của Rust gắn với dữ liệu nên không thể quên lock khi truy cập.

= Ôn tập

== Bài tập
+ Vì sao `Relaxed` đủ cho counter nhưng không đủ cho cờ `ready`?
+ `FUTEX_WAIT` cần tham số `expected` để làm gì?
+ Vì sao condvar phải dùng `while`?

=== Đáp án
+ Counter chỉ cần atomicity. Cờ `ready` còn phải publish dữ liệu khác.
+ Ngăn lost wakeup khi giá trị đổi trước lúc ngủ.
+ Spurious wakeup, hoặc thread khác đã lấy item trước.

== Đọc thêm
- `man 2 futex`, `man 7 pthreads`.
- Ulrich Drepper, _Futexes Are Tricky_.
- Mara Bos, _Rust Atomics and Locks_.
