#set document(title: "Linux I/O: epoll và io_uring")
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
  #text(size: 22pt, weight: "bold")[epoll và io_uring]
  #v(2pt)
  #text(size: 11pt, fill: luma(80))[Hai cơ chế I/O quan trọng cho server hiệu năng cao trên Linux.]
]
#v(8pt)
#note[Ý chính][`epoll` là *readiness* model: kernel báo FD nào đã sẵn sàng, sau đó application tự gọi `read` hoặc `write`. `io_uring` là *completion* model: application gửi yêu cầu, kernel thực hiện rồi báo kết quả.]
#{ set text(size: 9pt)
  block(text(size: 13pt, weight: "bold")[Mục lục])
  columns(2, outline(title: none, depth: 2, indent: 1.2em)) }

= Nền tảng I/O

== System call và chi phí
Application yêu cầu I/O qua *system call*. Mỗi system call phải chuyển từ user mode sang kernel mode rồi quay lại. Chi phí gồm việc chuyển mode, các mitigation cho lỗ hổng CPU và ảnh hưởng lên cache. Server xử lý hàng triệu operation mỗi giây sẽ thấy chi phí này rõ rệt.

== Blocking và non-blocking
Với *blocking I/O*, `read` trên socket chưa có dữ liệu sẽ đưa thread vào trạng thái ngủ. Với *non-blocking I/O* (`O_NONBLOCK`), `read` trả về ngay lỗi `EAGAIN`. Gọi lại liên tục (*busy polling*) làm phí CPU.

== I/O model
#tb((auto, 1fr, 1fr), [Model], [Cách hoạt động], [Hạn chế],
 [Một thread mỗi connection], [Code tuần tự, dùng blocking I/O.], [Tốn stack và context switch.],
 [*I/O multiplexing*], [Một thread chờ nhiều FD.], [Phải tự quản lý state.],
 [*Asynchronous I/O*], [Gửi operation, nhận completion.], [Quản lý buffer lifetime khó hơn.])

*C10K problem* là câu hỏi làm sao phục vụ 10 nghìn connection đồng thời trên một máy. Nó thúc đẩy các cơ chế như `epoll`.

== select và poll
`select` và `poll` yêu cầu truyền *toàn bộ* danh sách FD ở mỗi lần gọi, và kernel quét hết danh sách. Chi phí là $O(n)$ theo số FD được theo dõi. `select` còn bị giới hạn bởi `FD_SETSIZE`, thường là 1024.

= epoll

== API
`epoll` có từ kernel 2.5.44. Nó tách việc *đăng ký* FD khỏi việc *chờ event*.

```c
int epoll_create1(int flags);
int epoll_ctl(int epfd, int op, int fd, struct epoll_event *event);
int epoll_wait(int epfd, struct epoll_event *events, int maxevents, int timeout);
```

- `epoll_create1` tạo một epoll instance, trả về FD.
- `epoll_ctl` thêm (`ADD`), sửa (`MOD`) hoặc xóa (`DEL`) FD trong *interest list*.
- `epoll_wait` ngủ cho tới khi có FD sẵn sàng hoặc hết timeout.

== Cấu trúc bên trong
Kernel giữ *interest list* bằng *red-black tree* và một *ready list*. Khi device có dữ liệu, callback đưa entry vào ready list. `epoll_wait` chỉ lấy từ ready list, nên chi phí phụ thuộc số event sẵn sàng thay vì tổng số FD.

#figure(kind: image, caption: [Luồng event của epoll.])[#flow(([Network packet tới, socket có dữ liệu], blue1),
  ([Wakeup callback đưa entry vào *ready list*], green1), ([`epoll_wait` trả về danh sách event], orange1),
  ([Application gọi `read` hoặc `write`], red1))]

```python
def epoll_ctl_add(ep, fd, mask):
    item = Item(fd, fd.open_file, mask)
    ep.interest.insert(item)                 # Red-black tree, O(log n).
    fd.open_file.wait_queue.add(lambda: on_ready(ep, item))
    if fd.open_file.poll() & mask:
        ep.ready.add(item)

def on_ready(ep, item):
    ep.ready.add(item)
    ep.waiters.wake()

def epoll_wait(ep, maxevents):
    while not ep.ready:
        ep.waiters.sleep()
    out, requeue = [], []
    while ep.ready and len(out) < maxevents:
        item = ep.ready.pop()
        events = item.file.poll() & item.mask
        if events:
            out.append((item.fd, events))
            if not item.edge_triggered:
                requeue.append(item)         # Level-triggered: check again later.
    ep.ready.update(requeue)
    return out
```

== Event flag
#tb((auto, 1fr), [Flag], [Ý nghĩa],
 [`EPOLLIN`], [Có thể đọc, hoặc có connection chờ `accept`.],
 [`EPOLLOUT`], [Có thể ghi.],
 [`EPOLLRDHUP`], [Peer đã đóng chiều ghi.],
 [`EPOLLERR`, `EPOLLHUP`], [Lỗi hoặc hang up. Luôn được báo.],
 [`EPOLLET`], [Edge-triggered.],
 [`EPOLLONESHOT`], [Báo một lần, sau đó phải re-arm bằng `MOD`.],
 [`EPOLLEXCLUSIVE`], [Hạn chế đánh thức nhiều waiter cùng lúc (4.5).])

== Level-triggered và edge-triggered
*Level-triggered* (LT, default) báo event *chừng nào* điều kiện còn đúng. *Edge-triggered* (ET) báo khi có *thay đổi*, ví dụ dữ liệu mới tới. Giả sử 2000 byte tới và application chỉ đọc 500 byte. LT sẽ báo tiếp ở lần `epoll_wait` sau. ET có thể không báo nữa cho tới khi có dữ liệu mới, nên connection bị treo.

Quy tắc cho ET: dùng non-blocking FD và đọc hoặc ghi tới khi gặp `EAGAIN`.

```python
def on_readable_edge_triggered(conn):
    while True:
        try:
            data = conn.sock.recv(4096)
        except BlockingIOError:
            return                  # Drained: safe to wait for the next edge.
        if not data:
            conn.close()
            return
        conn.handle(data)
```

== Pitfall
- Regular file luôn được coi là sẵn sàng, `epoll_ctl` trả `EPERM`. `epoll` không giải quyết được disk I/O bất đồng bộ.
- Đăng ký gắn với *open file description*. Nếu FD đã được `dup`, `close` một FD chưa chắc đã gỡ đăng ký.
- Đăng ký `EPOLLOUT` thường trực ở LT mode làm vòng lặp quay liên tục. Chỉ bật khi còn dữ liệu chờ ghi.
- *Thundering herd*: nhiều thread cùng thức vì một event. Dùng `EPOLLEXCLUSIVE`, `EPOLLONESHOT` hoặc mỗi thread một listener với `SO_REUSEPORT`.

== Reactor pattern
Một *event loop* chờ event rồi gọi handler. Đây là *reactor pattern*, nền tảng của nginx, Redis, libuv và Tokio (qua thư viện mio). Handler không được block, công việc nặng CPU nên chuyển sang thread pool.

== Echo server với Rust
Server dùng LT mode và có *backpressure*: khi còn dữ liệu chưa ghi thì ngừng đọc.

```rust
use std::collections::HashMap;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, RawFd};

struct Conn {
    stream: TcpStream,
    pending: Vec<u8>, // Bytes not yet written back.
}

fn ctl(ep: RawFd, op: i32, fd: RawFd, events: i32) -> io::Result<()> {
    let mut ev = libc::epoll_event { events: events as u32, u64: fd as u64 };
    if unsafe { libc::epoll_ctl(ep, op, fd, &mut ev) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

// Returns false when the connection must be closed.
fn drive(c: &mut Conn) -> bool {
    let mut buf = [0u8; 4096];
    if c.pending.is_empty() {
        match c.stream.read(&mut buf) {
            Ok(0) => return false, // Peer closed.
            Ok(n) => c.pending.extend_from_slice(&buf[..n]),
            Err(e) if e.kind() == ErrorKind::WouldBlock => return true,
            Err(_) => return false,
        }
    }
    match c.stream.write(&c.pending) {
        Ok(n) => {
            c.pending.drain(..n); // Keep the unwritten tail.
            true
        }
        Err(e) => e.kind() == ErrorKind::WouldBlock,
    }
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7001")?;
    listener.set_nonblocking(true)?;
    let lfd = listener.as_raw_fd();
    let ep = unsafe { libc::epoll_create1(libc::EPOLL_CLOEXEC) };
    if ep < 0 {
        return Err(io::Error::last_os_error());
    }
    ctl(ep, libc::EPOLL_CTL_ADD, lfd, libc::EPOLLIN)?;

    let mut conns: HashMap<RawFd, Conn> = HashMap::new();
    let mut events = [libc::epoll_event { events: 0, u64: 0 }; 64];
    loop {
        let n = unsafe { libc::epoll_wait(ep, events.as_mut_ptr(), 64, -1) };
        if n < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == ErrorKind::Interrupted {
                continue;
            }
            return Err(e);
        }
        for ev in &events[..n as usize] {
            let fd = ev.u64 as RawFd;
            if fd == lfd {
                while let Ok((stream, _)) = listener.accept() {
                    stream.set_nonblocking(true)?;
                    let cfd = stream.as_raw_fd();
                    ctl(ep, libc::EPOLL_CTL_ADD, cfd, libc::EPOLLIN)?;
                    conns.insert(cfd, Conn { stream, pending: Vec::new() });
                }
                continue;
            }
            let Some(c) = conns.get_mut(&fd) else { continue };
            if drive(c) {
                // Backpressure: stop reading until pending data is flushed.
                let want = if c.pending.is_empty() { libc::EPOLLIN } else { libc::EPOLLOUT };
                ctl(ep, libc::EPOLL_CTL_MOD, fd, want)?;
            } else {
                conns.remove(&fd); // Drop closes the fd and removes it from epoll.
            }
        }
    }
}
```

= io_uring

== Động lực
`io_uring` xuất hiện từ kernel 5.1, do Jens Axboe phát triển. AIO cũ của Linux chủ yếu hữu ích với `O_DIRECT` và có nhiều giới hạn. `io_uring` hỗ trợ cả file, socket và nhiều operation khác, đồng thời cho phép gộp nhiều yêu cầu vào một system call.

== Hai ring buffer
Application và kernel chia sẻ memory qua `mmap`, gồm *SQ* (Submission Queue) và *CQ* (Completion Queue). Yêu cầu là *SQE*, kết quả là *CQE*.

#figure(kind: image, caption: [Vòng đời của một request.], grid(columns: (1fr, auto, 1fr, auto, 1fr), column-gutter: 5pt, align: horizon,
  cell([Application ghi *SQE*], blue1), [→ SQ →], cell([Kernel thực thi], green1), [→ CQ →], cell([Application đọc *CQE*], orange1)))

Mỗi ring là single-producer single-consumer giữa hai phía, đồng bộ bằng head và tail với *memory barrier*. Với SQ, application tăng tail và kernel tăng head. Với CQ thì ngược lại. SQ chứa index trỏ vào mảng SQE.

SQE gồm `opcode`, `fd`, địa chỉ buffer, `len`, `offset`, `flags` và `user_data`. CQE gồm `user_data`, `res` và `flags`. `user_data` được trả nguyên vẹn để ghép kết quả với yêu cầu. `res` âm là `-errno`.

== System call
- `io_uring_setup`: tạo ring.
- `io_uring_enter`: submit SQE và có thể chờ completion.
- `io_uring_register`: đăng ký buffer, file và tài nguyên khác.

Đa số chương trình dùng *liburing* (C) hoặc crate `io-uring` (Rust).

```python
def event_loop(ring):
    ring.submit(accept_request())
    while True:
        ring.enter(wait_for=1)              # Submit queued SQEs and wait.
        for cqe in ring.drain_completions():
            state = lookup(cqe.user_data)
            next_request = state.advance(cqe.res)
            if next_request:
                ring.queue(next_request)    # No syscall yet: batching.
```

== Kernel thực thi ra sao
Khi submit, kernel thử chạy operation ở chế độ non-blocking. Nếu FD chưa sẵn sàng và hỗ trợ poll, kernel gắn *internal poll* rồi thử lại khi có event. Operation buộc phải block được chuyển cho worker pool *io-wq*. Completion có thể tới *khác thứ tự* submit.

== Tính năng tối ưu
#tb((auto, 1fr), [Tính năng], [Tác dụng],
 [Batching], [Nhiều operation trong một lần `io_uring_enter`.],
 [*SQPOLL*], [Kernel thread đọc SQ, giảm system call. Tốn CPU khi polling và cần wakeup khi thread đã ngủ.],
 [*Registered files*], [Giảm chi phí tra FD và đếm reference.],
 [*Registered buffers*], [Pin memory một lần thay vì mỗi request.],
 [*IOPOLL*], [Polling completion của storage, dùng với `O_DIRECT`.],
 [*Linked SQE*], [`IOSQE_IO_LINK` tạo chuỗi thực thi tuần tự.],
 [*Multishot*], [Một SQE sinh nhiều CQE, ví dụ accept (5.19) và recv (6.0). Kiểm tra cờ `IORING_CQE_F_MORE`.],
 [*Provided buffer ring*], [Kernel chọn buffer khi dữ liệu tới, không phải cấp sẵn cho mỗi connection (5.19).],
 [*Zero-copy send*], [Giảm chép dữ liệu (6.0). Phải chờ notification trước khi dùng lại buffer.],
 [*DEFER_TASKRUN*], [Application kiểm soát thời điểm xử lý completion work (6.1).])

== Buffer lifetime
Buffer đã submit thuộc quyền sử dụng của kernel cho tới khi nhận CQE. Giải phóng hoặc di chuyển buffer sớm gây *memory corruption*. Vì vậy trong Rust, `push` SQE là thao tác `unsafe`. Việc hủy request (`AsyncCancel`, linked timeout) cũng chỉ hoàn tất khi CQE tương ứng đã về.

CQ đầy cũng cần chú ý. Kernel mới giữ lại completion tràn (feature `NODROP`), nhưng application vẫn nên drain CQ đều đặn và giới hạn số request đang bay.

== Echo server với Rust
Đây là *proactor pattern*: handler chạy khi operation đã xong. Mỗi connection chỉ có một request đang bay, nên việc quản lý buffer đơn giản.

```rust
use io_uring::{opcode, squeue, types, IoUring};
use std::collections::HashMap;
use std::io;
use std::net::TcpListener;
use std::os::fd::{AsRawFd, RawFd};

const ACCEPT: u64 = 1;
const RECV: u64 = 2;
const SEND: u64 = 3;

struct Conn {
    buf: Box<[u8; 4096]>, // Heap address stays stable while the kernel uses it.
    len: usize,
    sent: usize,
}

fn tag(op: u64, fd: RawFd) -> u64 {
    (op << 32) | fd as u64
}

fn push(ring: &mut IoUring, sqe: squeue::Entry) -> io::Result<()> {
    // Safety: every buffer outlives its request (one request per connection).
    while unsafe { ring.submission().push(&sqe) }.is_err() {
        ring.submit()?; // SQ is full, flush it first.
    }
    Ok(())
}

fn accept(fd: RawFd) -> squeue::Entry {
    opcode::Accept::new(types::Fd(fd), std::ptr::null_mut(), std::ptr::null_mut())
        .build()
        .user_data(tag(ACCEPT, fd))
}

fn recv(fd: RawFd, c: &mut Conn) -> squeue::Entry {
    opcode::Recv::new(types::Fd(fd), c.buf.as_mut_ptr(), c.buf.len() as u32)
        .build()
        .user_data(tag(RECV, fd))
}

fn send(fd: RawFd, c: &Conn) -> squeue::Entry {
    let rest = &c.buf[c.sent..c.len];
    opcode::Send::new(types::Fd(fd), rest.as_ptr(), rest.len() as u32)
        .flags(libc::MSG_NOSIGNAL)
        .build()
        .user_data(tag(SEND, fd))
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7002")?;
    let lfd = listener.as_raw_fd();
    let mut conns: HashMap<RawFd, Conn> = HashMap::new();
    let mut ring = IoUring::new(256)?;
    push(&mut ring, accept(lfd))?;

    loop {
        ring.submit_and_wait(1)?; // One syscall: submit and wait.
        let done: Vec<(u64, i32)> =
            ring.completion().map(|c| (c.user_data(), c.result())).collect();
        for (data, res) in done {
            let (op, fd) = (data >> 32, data as u32 as RawFd);
            if op == ACCEPT {
                if res >= 0 {
                    let mut c = Conn { buf: Box::new([0; 4096]), len: 0, sent: 0 };
                    push(&mut ring, recv(res, &mut c))?;
                    conns.insert(res, c);
                }
                push(&mut ring, accept(lfd))?;
                continue;
            }
            let Some(c) = conns.get_mut(&fd) else { continue };
            if res <= 0 {
                conns.remove(&fd); // No request is in flight for this fd now.
                unsafe { libc::close(fd) };
                continue;
            }
            if op == RECV {
                c.len = res as usize;
                c.sent = 0;
            } else {
                c.sent += res as usize;
            }
            let next = if c.sent < c.len { send(fd, c) } else { recv(fd, c) };
            push(&mut ring, next)?;
        }
    }
}
```

== Bảo mật
`io_uring` có attack surface lớn và từng có nhiều lỗ hổng. Docker default seccomp profile chặn nó, và nhiều môi trường hạn chế nó. Từ 6.6 có sysctl `kernel.io_uring_disabled`. Công cụ giám sát dựa trên system call có thể không thấy các operation đi qua ring.

= So sánh và thực hành

== So sánh
#tb((auto, 1fr, 1fr), [Tiêu chí], [epoll], [io_uring],
 [Model], [Readiness.], [Completion.],
 [System call], [`epoll_wait` cộng từng `read`, `write`.], [Một `enter` cho nhiều operation, có thể ít hơn với SQPOLL.],
 [Disk file], [Không hỗ trợ.], [Hỗ trợ.],
 [Buffer], [Chỉ cần lúc gọi `read`.], [Phải sống tới khi có CQE.],
 [Độ phức tạp], [Thấp hơn.], [Cao hơn.],
 [Availability], [Gần như mọi Linux.], [Phụ thuộc version và policy.])

`io_uring` không tự động nhanh hơn. Lợi ích rõ khi batching được nhiều hoặc có nhiều disk I/O. Với số connection ít hoặc workload bị giới hạn bởi CPU, khác biệt có thể không đáng kể. Hãy benchmark trên workload thật.

== Build và chạy
Đặt hai file vào `src/bin/`, tên `epoll_echo.rs` và `uring_echo.rs`. Cả hai cần Linux, trên macOS hãy chạy trong một Linux VM (ví dụ Lima).

```toml
[package]
name = "echo"
version = "0.1.0"
edition = "2021"

[dependencies]
libc = "0.2"
io-uring = "0.6"
```

```zsh
cargo run --release --bin epoll_echo     # Listens on 127.0.0.1:7001.
cargo run --release --bin uring_echo     # Listens on 127.0.0.1:7002.
nc 127.0.0.1 7001                        # Type a line, it is echoed back.
strace -c -f ./target/release/epoll_echo # Count system calls.
```

Hai server đã được build và chạy thử với 20 client đồng thời, mỗi client gửi 1 MiB, trên kernel 6.18. Đây là code học tập: chưa có timeout, giới hạn connection hay graceful shutdown. `epoll_echo` cũng dừng khi `ctl` hoặc `set_nonblocking` lỗi.

== Glossary
#tb((auto, 1fr), [Term], [Giải thích ngắn],
 [Backpressure], [Làm chậm phía gửi khi phía nhận xử lý không kịp.],
 [CQE, SQE], [Entry kết quả và entry yêu cầu.],
 [Edge-triggered], [Báo khi trạng thái thay đổi.],
 [Level-triggered], [Báo chừng nào điều kiện còn đúng.],
 [Multiplexing], [Một thread theo dõi nhiều FD.],
 [Proactor], [Pattern xử lý theo completion.],
 [Reactor], [Pattern xử lý theo readiness.],
 [Zero-copy], [Truyền dữ liệu với ít lần chép hơn.])

== Bài tập
+ Vì sao `epoll` hiệu quả hơn `poll` khi có nhiều connection idle?
+ ET mode mà chỉ đọc một lần thì có thể xảy ra gì?
+ Vì sao không dùng buffer trên stack của một hàm sắp return cho `io_uring`?
+ `res` trong CQE bằng 0 với `recv` trên TCP nghĩa là gì?

=== Đáp án
+ `epoll` giữ interest list trong kernel và chỉ trả về FD sẵn sàng.
+ Dữ liệu còn lại nằm trong socket buffer, không có edge mới nên connection bị treo.
+ Kernel có thể ghi vào địa chỉ đó sau khi stack frame đã bị dùng cho việc khác.
+ Peer đã đóng connection (khi buffer length lớn hơn 0).

== Đọc thêm
- `man 7 epoll`, `man 7 io_uring`.
- Jens Axboe, _Efficient IO with io_uring_.
- Tài liệu của liburing và crate `io-uring`.
