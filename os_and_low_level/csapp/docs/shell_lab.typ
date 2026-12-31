#set document(title: "Shell Lab bằng Rust")
#set page(paper: "a4", margin: 2cm, numbering: "1")
#set text(font: "Libertinus Serif", size: 11pt, lang: "vi")
#set par(justify: true)
#set heading(numbering: "1.1")
#show heading: set block(above: 1.4em, below: 0.8em)
#show raw: set text(font: "DejaVu Sans Mono")
#show raw.where(block: true): it => block(
  fill: luma(245), inset: 8pt, radius: 3pt, width: 100%,
  text(size: 8.5pt, it),
)
#set table(stroke: 0.5pt + luma(160), inset: 6pt)

#align(center)[
  #text(size: 20pt, weight: "bold")[Shell Lab bằng Rust: từ nền tảng OS đến từng dòng code]

  Giải thích `tsh` (Rust + nix): concept, flow, race, deadlock và giới hạn
]

#outline(title: [Mục lục], depth: 2)
#pagebreak()

= Shell thực chất làm gì

Shell là một chương trình user space bình thường. Nó lặp lại: đọc một dòng, parse, chạy chương trình, chờ (hoặc không chờ), rồi đọc tiếp. Phần khó không phải là chạy chương trình mà là *job control*: quản lý nhiều chương trình cùng lúc, trong khi các sự kiện (child chết, user bấm Ctrl-C) có thể xảy ra *bất cứ lúc nào*.

```
          syscall                  signal
tsh  ─────────────►  kernel  ─────────────►  tsh / children
(user space)       (process table, TTY, scheduler)
```

*Kernel* giữ toàn bộ sự thật về process. Shell chỉ giữ một bản sao (job table). Gần như mọi bug trong lab này là do bản sao lệch với sự thật.

= Process từ con số 0

== Process là gì

Process là một chương trình đang chạy, gồm address space riêng (code, data, heap, stack), bảng file descriptor, signal disposition và ít nhất một thread. Kernel định danh nó bằng *PID*.

== fork, exec, wait

- `fork()` nhân đôi process đang gọi. Nó return hai lần: parent nhận PID của child, child nhận 0. Memory được copy theo kiểu *copy-on-write*: page chỉ bị copy thật khi có bên ghi vào.
- `execve(path, argv, envp)` thay toàn bộ chương trình bên trong process hiện tại. PID giữ nguyên. Nếu thành công thì không bao giờ return.
- `waitpid()` cho parent biết child đã đổi trạng thái (exit, bị kill, stop, continue).

```
tsh (PID 100)
 │ fork
 ├──────────────► child (PID 101, vẫn là code của tsh)
 │                  │ setpgid, unblock signals
 │                  │ execve("/bin/sleep")
 │                  ▼
 │                sleep (PID 101)
 │                  │ exit
 │                  ▼
 │                zombie ◄── còn lại PID + exit status
 │ waitpid(101)
 ▼                (kernel xoá hẳn process)
```

*Zombie* là child đã chết nhưng parent chưa `waitpid`. Nó không chạy nhưng vẫn chiếm một slot trong process table. Gọi `waitpid` để thu hồi gọi là *reap*.

*Orphan* là process còn sống nhưng parent đã chết. Nó được `init` (hoặc một subreaper) nhận nuôi.

== Cái gì được giữ qua fork và exec

#table(
  columns: (1.3fr, 1fr, 1.4fr),
  table.header([*Thuộc tính*], [*Sau fork*], [*Sau exec*]),
  [Memory], [copy (COW)], [thay mới],
  [File descriptor], [copy], [giữ, trừ fd có `CLOEXEC`],
  [Signal mask], [giữ], [*giữ*],
  [Signal bị ignore], [giữ], [*giữ*],
  [Signal có handler], [giữ], [reset về default],
  [Process group], [giữ], [giữ],
)

Hai ô in đậm giải thích vì sao code cần `pre_exec`: shell block signal, child thừa hưởng mask, nếu không unblock thì `sleep` sẽ không chết vì Ctrl-C.

= Process group, session và terminal

Một *process group* là tập process nhận signal cùng nhau, định danh bằng *PGID* (bằng PID của leader). Một *session* chứa nhiều process group và gắn với tối đa một controlling terminal.

Terminal (TTY driver trong kernel) nhớ đúng một *foreground process group*. Khi bạn bấm Ctrl-C, TTY gửi `SIGINT` cho *mọi process* trong group đó. Ctrl-Z gửi `SIGTSTP`, Ctrl-\\ gửi `SIGQUIT`.

```
session
├── pgrp 100 : tsh            ◄── terminal foreground group
├── pgrp 101 : sleep 100 &    (job 1)
└── pgrp 102 : sleep 50       (job 2, foreground theo tsh)
```

Đây là điểm mấu chốt: `tsh` không gọi `tcsetpgrp`, nên với terminal thì `tsh` *luôn* là foreground. Ctrl-C chỉ tới `tsh`, và `tsh` tự forward bằng `killpg(102, SIGINT)`. Nếu child không được tách sang group riêng (`process_group(0)`), một lần Ctrl-C sẽ giết cả background job.

"Foreground" vì vậy có hai nghĩa: *của terminal* (kernel) và *của shell* (một field trong job table).

= Signal

== Vòng đời

Signal là thông báo bất đồng bộ từ kernel tới process.

+ *Generate*: có sự kiện (child exit, phím Ctrl-C, `kill`).
+ *Pending*: signal đã sinh ra nhưng chưa được giao.
+ *Deliver*: kernel thực hiện disposition (default, ignore hoặc chạy handler).

*Blocked* (nằm trong signal mask) nghĩa là giữ ở pending, không phải vứt đi.

#table(
  columns: (1fr, 1.6fr, 1fr),
  table.header([*Signal*], [*Nguyên nhân*], [*Default action*]),
  [`SIGCHLD` (17)], [child exit, stop, continue], [ignore],
  [`SIGINT` (2)], [Ctrl-C], [terminate],
  [`SIGTSTP` (20)], [Ctrl-Z], [stop],
  [`SIGQUIT` (3)], [Ctrl-\\], [core dump],
  [`SIGCONT` (18)], [`bg`, `fg`], [continue],
  [`SIGTTIN` (21)], [đọc terminal khi không ở foreground], [stop],
)

Số ở trên là của Linux x86-64 và ARM64.

== Signal không được xếp hàng

Standard signal chỉ có một bit pending cho mỗi loại. Ba child chết gần nhau có thể chỉ sinh *một* `SIGCHLD`. Vì vậy `SIGCHLD` phải được hiểu là "có gì đó đã đổi", không phải "một child đã chết". Đó là lý do `reap` gọi `waitpid` trong `loop` cho tới khi hết.

== Signal mask là gì

*Mask* (bitmask) là một số nguyên mà mỗi bit là một công tắc bật hoặc tắt. *Signal mask* là tập signal mà một thread đang block: bit bật nghĩa là signal đó được giữ ở pending. Trên Linux, signal số n ứng với bit n-1.

#table(
  columns: (1fr, 1fr, 1fr),
  table.header([*Signal*], [*Bit*], [*Giá trị hex*]),
  [`SIGINT` (2)], [1], [`0x00002`],
  [`SIGQUIT` (3)], [2], [`0x00004`],
  [`SIGCHLD` (17)], [16], [`0x10000`],
  [`SIGTSTP` (20)], [19], [`0x80000`],
  [Cả bốn (OR lại)], [], [`0x90006`],
)

Bạn thấy đúng giá trị này ở dòng `SigBlk` khi chạy `grep SigBlk /proc/<pid của tsh>/status`.

=== Dùng thế nào

Có hai bước: tạo một *signal set* (`SigSet`), rồi áp nó vào mask.

#table(
  columns: (1.3fr, 1fr, 1.6fr),
  table.header([*nix*], [*C*], [*Tác dụng*]),
  [`SigSet::empty()`, `add`], [`sigemptyset`, `sigaddset`], [tạo set, chưa ảnh hưởng gì tới mask],
  [`thread_block`], [`SIG_BLOCK`], [mask mới = mask cũ OR set],
  [`thread_unblock`], [`SIG_UNBLOCK`], [mask mới = mask cũ AND NOT set],
  [`thread_set_mask`], [`SIG_SETMASK`], [thay toàn bộ mask bằng set],
  [`wait`], [`sigwait`], [chờ và lấy ra một signal pending trong set],
)

```rust
use nix::sys::signal::{SigSet, SigmaskHow, Signal, pthread_sigmask, raise};

fn main() -> nix::Result<()> {
    let mut set = SigSet::empty();
    set.add(Signal::SIGINT);

    // Save the previous mask while blocking
    let mut old = SigSet::empty();
    pthread_sigmask(SigmaskHow::SIG_BLOCK, Some(&set), Some(&mut old))?;

    // The signal stays pending instead of killing the process
    raise(Signal::SIGINT)?;
    println!("still alive");

    // Take the pending signal out synchronously
    println!("received {}", set.wait()?);

    // Restore the previous mask
    pthread_sigmask(SigmaskHow::SIG_SETMASK, Some(&old), None)
}
```

Trong `tsh`, mask được dùng ở ba chỗ: main thread gọi `thread_block` cho bốn signal, signal thread gọi `wait` trên cùng set đó, và child gọi `thread_unblock` trong `pre_exec` trước khi `exec`.

Lưu ý: `SIGKILL` và `SIGSTOP` không thể block. Block khác với ignore: signal bị ignore thì bị bỏ đi, signal bị block thì chờ.

== Vì sao signal handler nguy hiểm

Handler cắt ngang thread tại một instruction bất kỳ. Giả sử main đang trong `println!` và giữ lock của stdout:

```
main: lock(stdout) ─► đang ghi ─╳ bị signal cắt ngang
handler:                println! ─► lock(stdout) ─► chờ mãi
```

Handler chờ lock, còn chủ của lock không thể chạy tiếp vì handler chưa return. Tuỳ loại lock, kết quả là deadlock, panic hoặc hỏng dữ liệu. Chỉ các hàm *async-signal-safe* (như `write`, `waitpid`, `kill`) được phép gọi trong handler. `malloc`, `println!`, `Mutex::lock` thì không.

== Giải pháp: biến bất đồng bộ thành đồng bộ

Code block 4 signal rồi cho một thread riêng gọi `sigwait`. Signal nằm ở pending cho tới khi thread đó *chủ động lấy ra*. Không có gì bị cắt ngang, nên thread này là code bình thường.

Signal mask là của *từng thread*, disposition là của *cả process*. Thread mới thừa hưởng mask của thread tạo ra nó, nên phải `thread_block` *trước* `thread::spawn`. Nếu làm ngược lại, có một khoảng mà signal được giao theo default action và `SIGINT` giết luôn shell.

= Kiến trúc của code

```
  REPL thread (main)                 signal thread
  ──────────────────                 ─────────────
  read_line                          sigwait ◄── CHLD/INT/TSTP/QUIT
  parse                                 │
  builtin / launch / resume             ├─ CHLD: reap()
           │                            ├─ INT/TSTP: killpg(fg)
           │                            └─ QUIT: exit
           ▼                            ▼
      ┌────────────────── Shared (Arc) ──────────────────┐
      │         Mutex<JobTable>        Condvar           │
      └──────────────────────────────────────────────────┘
```

- `Arc`: hai thread cùng sở hữu `Shared`.
- `Mutex`: mỗi lúc chỉ một thread đọc hoặc sửa job table. Compiler bắt buộc điều này vì dữ liệu nằm *bên trong* mutex.
- `Condvar`: cho REPL ngủ tới khi job table đổi.

== Data model

`JobTable` là `BTreeMap<usize, Job>` với key là job ID (JID). `BTreeMap` giữ key theo thứ tự, nên `jobs` in ra đã sorted và JID mới là `max + 1`. Tra theo PID là scan O(n), chấp nhận được vì n rất nhỏ.

State machine của một job:

#table(
  columns: (1fr, 2fr, 1fr),
  table.header([*Từ*], [*Sự kiện*], [*Đến*]),
  [(mới)], [`cmd`], [Foreground],
  [(mới)], [`cmd &`], [Background],
  [Foreground], [Ctrl-Z hoặc bị stop], [Stopped],
  [Background], [`SIGTTIN`, `kill -TSTP`], [Stopped],
  [Stopped], [`fg`], [Foreground],
  [Stopped], [`bg` hoặc `kill -CONT` từ ngoài], [Background],
  [Background], [`fg`], [Foreground],
  [bất kỳ], [exit hoặc chết vì signal], [bị xoá],
)

*Invariant*: tối đa một job ở `Foreground`, vì REPL bị chặn trong lúc còn job foreground nên không thể tạo thêm.

= Flow chi tiết

== Khởi động

`main` đọc `-v` và `-p` (tắt prompt để test driver so sánh output). `Shell::new` làm ba việc theo đúng thứ tự: tạo `SigSet`, block trên main thread, spawn signal thread. Sau đó `run` là vòng REPL. `read_line` trả về 0 nghĩa là EOF (Ctrl-D) và shell thoát.

`stdout` được `flush` trước khi đọc vì prompt không có newline, nên nó còn nằm trong buffer.

== Output: say! và warn!

`println!` panic khi ghi thất bại, ví dụ đầu đọc của pipe đã đóng. Panic trong signal thread nghĩa là không còn ai reap child. Vì vậy code dùng hai macro bọc `writeln!` và bỏ qua lỗi:

```rust
macro_rules! say {
    ($($arg:tt)*) => {{
        let _ = writeln!(io::stdout(), $($arg)*);
    }};
}
```

Cùng lý do đó, `run` không dùng `?` với `flush`. Nếu dùng, một stdout đã đóng sẽ làm shell tự thoát.

== parse

Hàm này lặp trên `rest`:

- Nếu bắt đầu bằng `'`, `split_once` lấy phần giữa hai dấu quote. Thiếu quote đóng thì lấy hết phần còn lại.
- Ngược lại, `split_at` tại whitespace đầu tiên.
- `pop_if` bỏ `&` ở cuối và đặt `background = true`.

Hạn chế: `'&'` có quote vẫn bị hiểu là background, `a'b c'` không được ghép như `bash`, và không có pipe, redirect hay `$VAR`.

`let ... else` và `split_first` tách command name khỏi args mà không cần index, nên không thể panic vì out of bounds.

== launch

```
1. Command::new(name).args(args).process_group(0)
2. pre_exec: unblock signals trong child
3. lock job table            ◄── quan trọng
4. spawn
5. jobs.add(pid, state)
6a. background: in "[jid] (pid) cmd", drop guard khi return
6b. foreground: wait_foreground(guard)
```

`pre_exec` là `unsafe` vì closure chạy trong child sau `fork`. Process cha đang có 2 thread, nhưng child chỉ có *một* thread (thread gọi fork). Nếu thread kia đang giữ lock của `malloc` lúc fork, child nhận một lock bị khoá mà không còn ai mở. Nên trong closure chỉ được gọi hàm async-signal-safe. `pthread_sigmask` thoả điều kiện đó.

`spawn` chỉ trả về `Ok` khi `exec` đã thành công. Nếu `exec` lỗi, child báo lỗi về parent qua một pipe nội bộ, std tự `wait` child đó rồi trả `Err`. Nhờ vậy shell in được `Command not found` mà không tạo job.

Drop `Child` không kill và không wait. Việc reap thuộc về signal thread.

== wait_foreground và Condvar

```rust
self.changed
    .wait_while(jobs, |jobs| jobs.foreground().is_some())
```

`wait_while` thực hiện:

+ Kiểm tra predicate khi đang giữ lock.
+ Nếu `true`: *mở lock và ngủ trong một bước atomic*.
+ Được đánh thức: lấy lại lock, quay về bước 1.

Bước atomic ngăn *lost wakeup*: nếu mở lock xong mới ngủ, `notify_all` có thể chen vào giữa và REPL ngủ mãi. Vòng kiểm tra lại predicate xử lý *spurious wakeup* (thức dậy không lý do) và trường hợp bảng đổi vì một background job.

== waitpid và các flag W

Chữ *W* là viết tắt của *wait*: đây là các option của `waitpid`. Mỗi flag là một bit, nên ghép bằng toán tử `|`.

```rust
// 0b0001 | 0b0010 | 0b1000 == 0b1011
let flags = WaitPidFlag::WNOHANG | WaitPidFlag::WUNTRACED | WaitPidFlag::WCONTINUED;
let status = waitpid(None, Some(flags))?;
```

#table(
  columns: (1.2fr, 0.5fr, 2.3fr),
  table.header([*Flag*], [*Bit*], [*Ý nghĩa*]),
  [`WNOHANG`], [1], [No hang: không đứng chờ. Chưa có gì để báo thì trả về ngay `StillAlive`.],
  [`WUNTRACED`], [2], [Báo cả child vừa bị stop. Tên có từ thời nói về child không bị debugger trace.],
  [`WCONTINUED`], [8], [Báo child đang stopped vừa được `SIGCONT` cho chạy tiếp.],
)

Không truyền flag nào thì `waitpid` block cho tới khi có child *kết thúc*.

Tham số đầu chọn child nào: `None` (C: -1) là bất kỳ child nào, PID dương là đúng child đó, 0 là child cùng process group với caller, số âm `-pgid` là child thuộc group `pgid`.

Kết quả trong C là một số `status` phải giải mã bằng các macro `WIF...` (wait if). nix giải mã sẵn thành enum `WaitStatus`:

#table(
  columns: (1.5fr, 1.6fr, 1.4fr),
  table.header([*C*], [*nix*], [*Nghĩa*]),
  [`WIFEXITED`, `WEXITSTATUS`], [`Exited(pid, code)`], [tự thoát với exit code],
  [`WIFSIGNALED`, `WTERMSIG`], [`Signaled(pid, sig, core)`], [chết vì signal],
  [`WIFSTOPPED`, `WSTOPSIG`], [`Stopped(pid, sig)`], [bị stop],
  [`WIFCONTINUED`], [`Continued(pid)`], [được chạy tiếp],
  [return 0], [`StillAlive`], [chưa có gì mới],
)

== reap

```
lock table
loop waitpid(any child, WNOHANG | WUNTRACED | WCONTINUED)
    StillAlive / ECHILD ─► break
    status              ─► jobs.update(status)
notify_all
unlock (guard bị drop)
```

- `None` nghĩa là bất kỳ child nào.
- `WNOHANG`: không block. Thiếu flag này, signal thread sẽ ngủ trong `waitpid` khi đang giữ lock, và cả shell đứng.
- `WUNTRACED`: báo cả child bị stop, không chỉ child đã chết.
- `WCONTINUED`: báo child được chạy tiếp.
- `ECHILD`: không còn child nào.
- `EINTR`: bị ngắt, thử lại.

`update` xử lý: `Exited` thì xoá im lặng, `Signaled` thì in và xoá, `Stopped` thì in và đổi state, `Continued` thì đổi job đang Stopped thành Background.

== Ctrl-C, từ phím bấm tới prompt

+ REPL đang ngủ trên condvar vì có foreground job.
+ User bấm Ctrl-C. TTY gửi `SIGINT` cho group của `tsh`.
+ `sigwait` trả về trong signal thread, thread này gọi `killpg` cho foreground job.
+ Child chết, kernel gửi `SIGCHLD` cho `tsh`.
+ `sigwait` trả về lần nữa. `reap` xoá job và gọi `notify_all`.
+ REPL thức dậy và in prompt.

Shell *không* tự xoá job khi forward `SIGINT`. Child có thể catch hoặc ignore signal. Chỉ `waitpid` mới nói sự thật.

== bg và fg

`let [arg] = args else` là slice pattern: đúng một argument. `JobSpec::parse` đổi `%2` thành `Jid(2)` và `123` thành `Pid(123)`, chỉ nhận số dương. Việc lọc này quan trọng vì `killpg` và `kill` hiểu 0 và số âm theo nghĩa đặc biệt.

Sau đó, khi đang giữ lock: tìm job, `killpg(SIGCONT)` cho cả group, đổi state, rồi `fg` thì chờ còn `bg` thì in một dòng.

= Race condition

*Race condition* xảy ra khi kết quả phụ thuộc vào thứ tự chạy mà chương trình không kiểm soát. Lưu ý: Rust chặn được *data race* (hai thread truy cập cùng memory không đồng bộ) trong safe code, nhưng không chặn được race condition ở mức logic.

== Race kinh điển: reap trước khi add

```
Không bảo vệ:
REPL:    spawn ─────────────────────────► add(pid)  job ma, fg chờ mãi
child:       chạy xong, exit
signal:            SIGCHLD ─► waitpid ─► không thấy pid

Có lock:
REPL:    lock ─ spawn ─ add ─ unlock (qua condvar hoặc return)
signal:            SIGCHLD ─► lock (chờ) ........ ─► waitpid ─► thấy job
```

Bản C block `SIGCHLD` quanh `fork` + `addjob`. Code này đạt cùng kết quả bằng lock. Lock phải được lấy *trước* `waitpid`, không phải sau. Nó cũng ngăn signal thread reap mất child mà std đang tự wait khi `exec` lỗi, tình huống có thể làm std panic.

== PID reuse

PID có thể được cấp lại *sau khi* process bị reap. Nếu `killpg` dùng PID cũ, signal có thể trúng process lạ. Ở đây reap, xoá job và `killpg` đều nằm dưới cùng một lock. Job còn trong table nghĩa là chưa bị reap, nên PID chưa bị cấp lại.

== Ctrl-C trong lúc đang spawn

Signal thread nhận `SIGINT` rồi chờ lock. Khi lấy được lock thì job đã có trong table, nên signal được forward đúng. Ngược lại, nếu nó lấy lock *trước* REPL thì chưa có foreground job và Ctrl-C bị bỏ qua. Cửa sổ này rất nhỏ và vô hại.

== SIGCONT từ bên ngoài (đã sửa)

Trước đây, nếu job đang Stopped và bạn chạy `kill -CONT` từ terminal khác, `jobs` vẫn báo `Stopped` vì code không xin `WCONTINUED`. Bản hiện tại nhận `WaitStatus::Continued` và chuyển job sang Background. Chỉ job đang Stopped mới đổi, vì `fg` đã tự đặt state Foreground trước đó.

= Deadlock và treo chương trình

*Deadlock* cần đủ 4 điều kiện Coffman: mutual exclusion, hold and wait, no preemption, circular wait. Phá được một điều kiện là hết deadlock. Code chỉ có *một* mutex do mình quản lý nên khó tạo circular wait giữa nhiều lock, nhưng vẫn có các bẫy sau.

*Lock hai lần trên cùng thread.* `std::sync::Mutex` không reentrant. Nếu sau này bạn gọi `self.list_jobs()` bên trong `launch` khi đang giữ guard, chương trình sẽ treo hoặc panic. Quy tắc: hàm cần table trong lúc caller giữ lock thì nhận `&JobTable` làm tham số.

*Giữ lock khi làm việc có thể block (vẫn còn).* `say!` trong `update` và `list_jobs` chạy dưới lock. Nếu stdout là pipe đã đầy và không ai đọc, thread ghi bị block, giữ luôn lock, và Ctrl-C không forward được. Cách sửa: copy dữ liệu ra, drop guard, rồi in. Đổi lại phải tự lo thứ tự giữa message và prompt.

*Signal thread bị panic (đã sửa).* Trước đây `println!` có thể panic khi stdout đã đóng, làm signal thread chết và lệnh foreground tiếp theo treo mãi. Hiện lỗi ghi được bỏ qua. `into_inner` vẫn giữ lại để xử lý mutex bị poison.

*Quên notify.* Mọi đường code làm job rời Foreground phải gọi `notify_all`. Hiện chỉ `reap` làm việc đó và nó luôn notify. Nếu thêm một nơi khác đổi state thì phải nhớ quy tắc này.

*Child ignore signal.* Nếu foreground job ignore `SIGINT`, shell chờ tiếp. Đây không phải deadlock mà là behavior đúng. Dùng Ctrl-Z rồi `kill` từ nơi khác.

= Vấn đề thực tế bạn có thể gặp

- *`cat`, `vim`, `python` bị stop ngay* với signal 21. Child không thuộc terminal foreground group nên đọc TTY là nhận `SIGTTIN`. Muốn sửa phải dùng `tcsetpgrp` để giao terminal cho job, lấy lại khi job stop hoặc kết thúc, và ignore `SIGTTOU` trong shell.
- *Thông báo chen vào prompt.* Background job bị kill thì message được in ngay, có thể nằm sau `tsh>`. Output của background job cũng trộn vào.
- *Ctrl-C ở prompt trống* không in prompt mới, vì shell vẫn đang block trong `read_line`.
- *stdin dùng chung.* Khi pipe một script vào `tsh`, Rust buffer trước nhiều dòng, nên child đọc stdin không thấy các dòng đó.
- *Thoát shell khi còn job.* `process::exit` không chạy destructor. Running job tiếp tục sống dưới dạng orphan. Group có process đang stopped và trở thành orphaned sẽ được kernel gửi `SIGHUP` rồi `SIGCONT`.
- *Grandchild.* Table chỉ theo dõi child trực tiếp. Nếu leader thoát mà con của nó còn chạy, job biến mất khỏi `jobs`.
- *macOS.* Behavior của `sigwait` với signal có default là ignore (`SIGCHLD`) có thể khác Linux. Code mới được chạy thử trên Linux, nên hãy chạy trong VM Linux.

= Tự kiểm chứng

Thử trong shell:

```
tsh> sleep 100 &
tsh> sleep 200          (bấm Ctrl-Z)
tsh> jobs
tsh> bg %2
tsh> fg %1              (bấm Ctrl-C)
tsh> cat                (quan sát SIGTTIN)
```

Quan sát từ terminal khác:

```bash
# PID, PPID, process group, terminal foreground group, state
ps -o pid,ppid,pgid,tpgid,stat,cmd --forest

# Trace process and signal syscalls across all threads
strace -f -e trace=process,signal ./target/debug/tsh
```

Trong cột `STAT`, `T` là stopped, `Z` là zombie, `S` là sleeping.

Thí nghiệm nên làm: bỏ `pre_exec` rồi bấm Ctrl-C vào `sleep`. Sau đó bỏ `process_group(0)` và quan sát background job. Cuối cùng chuyển lock trong `launch` xuống sau `spawn`, thêm `thread::sleep` 100 ms trước khi lock, rồi chạy `/bin/true` để tái hiện race reap trước khi add.

= Câu hỏi tự kiểm tra

+ Vì sao một `SIGCHLD` không đồng nghĩa với một child?
+ Vì sao phải block signal trước khi spawn thread?
+ Điều gì xảy ra nếu `reap` thiếu `WNOHANG`?
+ Vì sao `fg` phải `killpg` chứ không `kill`?
+ Rust đã an toàn, tại sao vẫn có thể có race condition?

Gợi ý đáp án nằm ở các mục về Signal, `reap`, process group và Race condition. Tham khảo: CS:APP chương 8 (Exceptional Control Flow) và chương 12 (Concurrent Programming), cùng các man page `signal(7)`, `waitpid(2)`, `credentials(7)`.
