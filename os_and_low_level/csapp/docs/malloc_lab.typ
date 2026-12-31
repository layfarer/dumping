#set document(title: "Malloc Lab: từ fundamentals đến allocator hoàn chỉnh")
#set page(paper: "a4", margin: (x: 2cm, y: 2.2cm), numbering: "1")
#set text(font: "Libertinus Serif", size: 11pt, lang: "vi")
#set par(justify: true)
#set heading(numbering: "1.1")
#set table(stroke: 0.5pt + luma(150), inset: 6pt)
#show heading: set text(fill: black, weight: "bold")
#show heading.where(level: 1): set text(size: 16pt)
#show heading.where(level: 2): set text(size: 12.5pt)
#show heading.where(level: 1): set block(above: 1.8em, below: 1em)
#show raw.where(block: true): it => block(fill: luma(244), inset: 9pt, radius: 4pt, width: 100%, text(size: 9pt, it))

#let free = rgb("#d8f0d8")
#let used = rgb("#f6d5c4")
#let meta = rgb("#d6e4f5")
#let pad = luma(225)
// Draws one horizontal heap strip from (label, width, color) cells.
#let strip(..cells) = block(width: 100%, breakable: false, grid(
  columns: cells.pos().map(c => c.at(1) * 1fr),
  ..cells.pos().map(c => rect(width: 100%, height: 2.6em, fill: c.at(2), stroke: 0.6pt,
    align(center + horizon, text(size: 8.5pt, c.at(0))))),
))
#let note(body) = block(inset: (left: 14pt, y: 4pt), stroke: (left: 2pt + luma(110)), width: 100%, body)

#block(inset: (left: 14pt, y: 6pt), stroke: (left: 4pt + black))[
  #text(size: 24pt, weight: "bold")[Malloc Lab]
  #linebreak()
  #text(size: 13pt, fill: luma(80))[Fundamentals của dynamic memory allocator, viết bằng Rust.]
]

#{
  set text(size: 9pt)
  set par(leading: 0.45em)
  outline(depth: 2, indent: auto)
}
#pagebreak()

= Bức tranh tổng thể

== Vì sao cần dynamic memory allocation
Size của global variable và stack frame phần lớn được quyết định lúc compile. Nhiều dữ liệu chỉ biết size lúc runtime, hoặc phải sống lâu hơn function tạo ra nó. Những dữ liệu đó nằm trên *heap*. *Allocator* là phần code quản lý heap: nhận request allocate, chọn một region gồm nhiều byte, và nhận lại region đó để dùng lại.

Có hai họ allocator. *Explicit allocator* yêu cầu chương trình tự gọi `free` (C `malloc`, Rust global allocator được gọi thông qua `Drop`). *Implicit allocator* hay garbage collector tự tìm block không còn reachable. Malloc Lab là explicit allocator.

== Virtual memory, process address space và brk
Mỗi process nhìn thấy một *virtual address space* riêng. OS và MMU ánh xạ từng *page* (thường 4 KiB) sang physical frame. Bố cục đơn giản hoá của một process trên Linux, address cao ở trên:

#table(columns: (1fr, 2fr),
  [*Region*], [*Nội dung*],
  [stack], [local variable, return address. Mở rộng về phía address thấp.],
  [mmap region], [shared library, file mapping, anonymous mapping],
  [heap], [kết thúc tại *program break* (`brk`). Mở rộng về phía address cao.],
  [`.bss`, `.data`], [global variable],
  [`.text`, `.rodata`], [code và constant],
)

System call `brk`/`sbrk` dời program break. Allocator thật còn dùng `mmap` cho block lớn. Trong lab, bạn *không* gọi OS trực tiếp. `memlib.c` cấp sẵn một array lớn (mặc định 20 MiB) và giả lập `sbrk` trên array đó.

#table(columns: (auto, 1fr),
  [*Function*], [*Ý nghĩa*],
  [`mem_sbrk(incr)`], [Tăng heap `incr` byte, trả về address đầu region mới, hoặc `(void *)-1` khi hết chỗ. Không cho phép `incr` âm.],
  [`mem_heap_lo()`], [Address của byte đầu tiên của heap.],
  [`mem_heap_hi()`], [Address của byte *cuối cùng* (không phải one past the end).],
  [`mem_heapsize()`], [Size của heap hiện tại],
  [`mem_pagesize()`], [Page size của hệ thống],
)

== Allocation khác với ownership trong Rust
Trong Rust thông thường, `Box`, `Vec` và `String` che đi allocator. `Drop` gọi `dealloc` cùng với một `Layout` (size và alignment). C `free(ptr)` thì *chỉ có pointer*. Vì vậy allocator kiểu C phải tự lưu size ở đâu đó, thường là ngay trước payload. Đây là lý do header tồn tại.

= Yêu cầu của lab

== Bốn function cần viết
#table(columns: (auto, 1fr),
  [`mm_init`], [Chuẩn bị heap rỗng. Trả về 0 nếu thành công, -1 nếu lỗi. Driver gọi lại trước *mỗi* trace, nên phải reset toàn bộ global.],
  [`mm_malloc`], [Trả về payload ít nhất `size` byte, aligned 8, không overlap với block đang allocated. Trả về NULL nếu thất bại.],
  [`mm_free`], [Free block do allocator này cấp. `free(NULL)` không làm gì.],
  [`mm_realloc`], [`ptr == NULL` tương đương malloc. `size == 0` tương đương free. Ngược lại, trả về block mới hoặc block cũ đã đổi size, giữ nguyên `min(old, new)` byte đầu.],
)

== Ràng buộc của một allocator
- *Xử lý request theo thứ tự bất kỳ.* Không được giả định mỗi malloc có free đi theo thứ tự LIFO.
- *Trả lời ngay.* Không được gom request lại hay đổi thứ tự.
- *Chỉ dùng heap* cho cấu trúc dữ liệu lớn. Lab cấm global array và global struct, chỉ cho phép scalar và pointer.
- *Alignment 8 byte.*
- *Không di chuyển block đã cấp.* Chương trình đang giữ raw address, nên không thể compaction.

== Naive allocator hoạt động ra sao
`mm-naive.c` mỗi lần malloc đều gọi `sbrk`, ghi size vào một ô 8 byte phía trước payload, còn `free` không làm gì. Nó đúng và rất nhanh, nhưng heap chỉ tăng. Toàn bộ phần còn lại của tài liệu là cách *reuse* memory.

= Hai mục tiêu: throughput và utilization

== Throughput
Số operation xử lý được trên một đơn vị thời gian. Muốn cao thì `malloc` và `free` phải chạm vào ít block nhất có thể.

== Peak memory utilization
Gọi $P_k$ là tổng *payload* đang allocated sau request thứ $k$, và $H_k$ là heap size lúc đó. Peak utilization sau $k + 1$ request là:
$ U_k = (max_(i <= k) P_i) / H_k $
Header, padding, block free không dùng được đều làm $H_k$ lớn hơn mà không làm $P_k$ tăng. Vì heap trong lab không thể thu nhỏ, mỗi lần `sbrk` thừa đều bị tính mãi.

== Performance index
$ P = w U + (1 - w) min(1, T / T_"libc") $
Với cấu hình mặc định của CS:APP, $w = 0.6$, $U$ là utilization trung bình trên các trace, và $T_"libc"$ là một constant trong `config.h`. Throughput vượt ngưỡng đó không được thêm điểm. Hãy đọc `config.h` của bản bạn có, vì khoá học có thể đổi các constant.

== Trade-off
Tìm kiếm kỹ hơn (best fit) thường tăng utilization nhưng giảm throughput. Thiết kế tốt là dùng cấu trúc dữ liệu để *thu hẹp không gian tìm kiếm*.

= Fragmentation

== Internal fragmentation
Phần nằm *bên trong* allocated block nhưng không phải payload: header, footer, padding do alignment, hoặc phần dư không split. Nó chỉ phụ thuộc vào các request đã xảy ra và cách bạn đóng gói block.

== External fragmentation
Tổng free memory đủ lớn nhưng không có block free nào *liên tiếp* đủ lớn:
#strip(("free 24", 3, free), ("used 16", 2, used), ("free 24", 3, free), ("used 16", 2, used))
Ở đây có 48 byte free, nhưng request cần block 32 byte vẫn thất bại. External fragmentation phụ thuộc vào request *tương lai*, nên không thể loại bỏ hoàn toàn. Chỉ có thể dùng heuristic.

== False fragmentation
Hai block free nằm cạnh nhau nhưng bị coi là hai block riêng. Đây là lỗi có thể sửa triệt để bằng *coalescing*.

== Ví dụ kinh điển làm utilization thấp
Chương trình xin xen kẽ block nhỏ và lớn, sau đó free tất cả block lớn, rồi xin block lớn hơn một chút:
#strip(("A nhỏ", 1, used), ("B lớn (free)", 4, free), ("A nhỏ", 1, used), ("B lớn (free)", 4, free))
Block nhỏ đóng vai "hàng rào" ngăn coalescing. Chiến lược giảm thiểu: khi split, đặt request nhỏ ở một đầu và request lớn ở đầu kia của block free, hoặc tách theo size class.

= Block format

== Alignment
Address aligned 8 nghĩa là chia hết cho 8, tức 3 bit thấp bằng 0. Công thức làm tròn lên bội của một số $a$ là power of 2:
```rust
const fn round_up(n: usize, a: usize) -> usize {
    // `a` must be a power of two; the caller rules out overflow.
    (n + a - 1) & !(a - 1)
}
```

== Header: một word chứa hai thông tin
Vì size của block luôn là bội của 8, 3 bit thấp của size luôn bằng 0 và có thể dùng làm flag. Header 4 byte lưu `size | alloc`.

#table(columns: (3fr, 1fr, 1fr, 1fr),
  [bit 31 .. 3], [bit 2], [bit 1], [bit 0],
  [size của cả block], [dự trữ], [`prev_alloc` (tối ưu)], [`alloc`],
)

Ví dụ: block 24 byte đang allocated có header `24 | 1 = 25 = 0x19`. Đọc size bằng `word & !0x7`, đọc flag bằng `word & 0x1`.

== Boundary tags
*Footer* là bản sao của header ở cuối block. Nhờ footer, từ một block có thể nhìn *lùi* sang block trước trong $O(1)$: word ngay trước header của mình chính là footer của hàng xóm.

#strip(("header\n4 B", 1, meta), ("payload + padding", 5, used), ("footer\n4 B", 1, meta))

*Block pointer* `bp` trỏ vào đầu payload. Các phép tính (theo byte):

#table(columns: (auto, 1fr),
  [header], [`bp - WSIZE`],
  [footer], [`bp + size - DSIZE`],
  [block kế tiếp], [`bp + size`],
  [block phía trước], [`bp - prev_size`, với `prev_size` đọc từ word tại `bp - DSIZE`.],
)

== Tính adjusted size
Với overhead 8 byte và block tối thiểu 16 byte: `asize = max(16, round_up(size + 8, 8))`.

#table(columns: (1fr, 1fr, 1fr, 1fr),
  [*request*], [*size + 8*], [*asize*], [*byte lãng phí*],
  [1], [9], [16], [15],
  [8], [16], [16], [8],
  [9], [17], [24], [15],
  [13], [21], [24], [11],
  [24], [32], [32], [8],
  [4072], [4080], [4080], [8],
)

== Prologue, epilogue và padding
#strip(("pad\n0", 1, pad), ("prologue\nhdr 8/1", 1.4, meta), ("prologue\nftr 8/1", 1.4, meta), ("các block thường", 4, free), ("epilogue\n0/1", 1.3, meta))
- *Padding* 4 byte đầu làm cho mọi payload rơi vào address chia hết cho 8, vì header chiếm 4 byte ngay trước payload.
- *Prologue* là block allocated 8 byte không bao giờ được free.
- *Epilogue* là header có size 0 và `alloc = 1`, đánh dấu cuối heap.

Hai sentinel này giúp `coalesce` không cần kiểm tra boundary. Khi extend heap, epilogue cũ trở thành header của block free mới, và epilogue mới được ghi ở cuối.

= Các thao tác cốt lõi

== Placement policy
#table(columns: (auto, 1fr, 1fr),
  [*Policy*], [*Cách chọn*], [*Đặc điểm*],
  [first fit], [Block đủ lớn đầu tiên tính từ đầu list.], [Đơn giản. Hay để lại mảnh vụn ở đầu list.],
  [next fit], [Tiếp tục từ vị trí tìm lần trước.], [Thường nhanh hơn, utilization có thể kém hơn. Con trỏ rover phải được sửa khi coalesce.],
  [best fit], [Block nhỏ nhất mà vẫn đủ], [Utilization tốt, phải duyệt nhiều.],
  [bounded best fit], [Sau fit đầu tiên, xét thêm N ứng viên.], [Cân bằng hai mục tiêu],
)

== Splitting
Nếu `block_size - asize >= MIN_BLOCK`, cắt block thành phần allocated và phần free. Nếu phần dư quá nhỏ để chứa metadata, cấp luôn cả block.
#block(breakable: false)[
  #strip(("trước: free 64", 8, free))
  #strip(("used 24", 3, used), ("free 40", 5, free))
]

== Coalescing: bốn trường hợp
Gọi block vừa free là X.
#table(columns: (auto, auto, auto, 1fr),
  [*Case*], [*prev*], [*next*], [*Kết quả*],
  [1], [used], [used], [Giữ nguyên X],
  [2], [used], [free], [X + next, pointer là X],
  [3], [free], [used], [prev + X, pointer là prev],
  [4], [free], [free], [prev + X + next, pointer là prev.],
)
Thứ tự rất quan trọng: *đọc hết* trạng thái và size của hàng xóm trước, rồi mới ghi. Nếu ghi header sớm, công thức tính footer sẽ dùng size mới và bạn có thể đọc sai vị trí.

*Immediate coalescing* gộp ngay khi free. *Deferred coalescing* gộp muộn, tránh việc gộp rồi lại split liên tục với cùng một size.

== Extend heap
Khi không tìm được fit, xin thêm `max(asize, CHUNKSIZE)` byte. Sau đó coalesce, vì block cuối heap trước đó có thể đang free. `CHUNKSIZE` lớn giúp giảm số lần gọi `sbrk`, nhưng phần thừa làm giảm utilization ở trace nhỏ.

== Luồng của malloc và free
```python
def malloc(size):
    if size == 0:
        return None
    asize = adjust(size)  # add overhead, then align
    block = find_fit(asize)  # search the free blocks
    if block is None:
        block = extend_heap(max(asize, CHUNKSIZE))  # ask memlib for more
    if block is None:
        return None  # out of memory
    place(block, asize)  # split if the remainder is large enough
    return block.payload


def free(ptr):
    block = block_of(ptr)
    block.mark_free()
    coalesce(block)  # merge with free neighbors
```

= Tổ chức free list

== Implicit free list
Không có pointer nào. Duyệt mọi block bằng cách cộng size. Thời gian `malloc` linear theo *tổng số block*, kể cả block allocated. `free` là $O(1)$ nhờ boundary tags. Đây là mốc đầu tiên nên hoàn thành.

== Explicit free list
Payload của block free không được dùng, nên ta lưu hai pointer `pred` và `succ` vào đó.
#strip(("header", 1, meta), ("pred", 1, free), ("succ", 1, free), ("unused", 3, free), ("footer", 1, meta))
`malloc` chỉ duyệt block free. Với target 32-bit, block tối thiểu là 4 + 4 + 4 + 4 = 16 byte. Với 64-bit, pointer 8 byte làm block tối thiểu thành 24 byte, trừ khi bạn lưu *offset* 4 byte tính từ đầu heap.

Chính sách chèn:
- *LIFO*: chèn vào đầu list, $O(1)$, locality tốt.
- *Address-ordered*: giữ list theo address, chèn tốn thời gian linear nhưng utilization thường tốt hơn.

Khi coalesce, phải *gỡ* hàng xóm free khỏi list trước khi gộp, rồi *chèn* block kết quả. Đây là nguồn bug phổ biến nhất.

== Segregated free lists
Nhiều list, mỗi list cho một *size class*, ví dụ: 16, 17..32, 33..64, 65..128, ..., lớn hơn 4096. `malloc` bắt đầu ở class nhỏ nhất có thể chứa `asize` và đi lên nếu class đó không có fit. First fit trong class gần giống best fit trên toàn heap.

Vì lab cấm global array, hãy đặt *array chứa các head pointer ở đầu heap* (cấp trong `mm_init`, trước prologue) và chỉ giữ một global trỏ tới nó. Chú ý số word phải giữ cho payload vẫn aligned 8.

Chỉ số class có thể tính bằng số bit:
```rust
/// Size class for a block size of at least 16 bytes.
fn class_of(size: usize, classes: usize) -> usize {
    // 16 -> 0, 17..=32 -> 1, 33..=64 -> 2, ...
    let log = size.next_power_of_two().trailing_zeros() as usize;
    (log - 4).min(classes - 1)
}
```

== Các cấu trúc khác
- *Simple segregated storage*: mỗi class chỉ chứa block cùng size, không split, không coalesce. Rất nhanh, dễ fragmentation.
- *Buddy system*: block có size là power of 2. Buddy tìm bằng XOR offset với size. Coalesce nhanh, internal fragmentation cao.
- *Balanced tree* hoặc trie theo size cho block lớn: best fit trong $O(log n)$.

= Tối ưu nâng cao

== Bỏ footer của allocated block
Footer chỉ cần để coalesce *với block trước khi nó free*. Lưu bit `prev_alloc` trong header của block sau, thì allocated block chỉ còn overhead 4 byte. Đổi lại, mỗi lần đổi trạng thái một block, phải cập nhật bit này ở block kế tiếp, kể cả epilogue.

== Realloc tại chỗ
Kiểm tra theo thứ tự, từ rẻ đến đắt:
+ `asize <= old_size`: giữ nguyên, hoặc split phần dư.
+ Block kế tiếp free và tổng đủ lớn: hấp thụ nó.
+ Block nằm cuối heap (kế tiếp là epilogue): chỉ `sbrk` phần còn thiếu.
+ Block trước free và đủ: gộp rồi dời dữ liệu bằng `ptr::copy` (hai region có thể overlap, không dùng `copy_nonoverlapping`).
+ Cuối cùng mới malloc, copy, free.

Hai trace `realloc` thường là nơi utilization thấp nhất. Lưu ý số byte copy là *payload cũ* (`block_size - overhead`), không phải block size.

== Các heuristic khác
- Chọn `CHUNKSIZE` bằng đo đạc, không đoán.
- Khi split, đặt request lớn về một phía để các block cùng cỡ nằm gần nhau.
- Tránh tối ưu riêng cho một trace cụ thể, vì nó che mất vấn đề của thiết kế.

= Viết allocator bằng Rust

== Raw pointer và unsafe
Allocator làm việc trên memory mà borrow checker không hiểu. Công cụ chính là raw pointer `*mut u8` và `NonNull<T>`. Deref, `add`, `sub` là `unsafe`. `add` và `sub` là undefined behavior nếu kết quả ra ngoài allocation gốc (ở đây là toàn bộ heap array của `memlib`).

Edition 2024 bật lint `unsafe_op_in_unsafe_fn`: bên trong `unsafe fn` vẫn nên viết `unsafe {}` kèm comment `SAFETY`.

```rust
use core::ptr::NonNull;

/// # Safety
/// `bp` must point just past a valid, 4-byte aligned header word.
unsafe fn read_header(bp: NonNull<u8>) -> u32 {
    // SAFETY: guaranteed by the caller.
    unsafe { bp.sub(4).cast::<u32>().read() }
}
```

Không tạo `&mut` tới heap region rồi giữ lại, vì hai reference aliasing nhau là undefined behavior. Đọc và ghi trực tiếp qua pointer.

== Gói invariant vào type
Một newtype `Block(NonNull<u8>)` giữ mọi pointer arithmetic ở một chỗ. Phần logic trong `heap.rs` khi đó đọc gần giống pseudocode. Đặt `debug_assert!` trong `set` để bắt size không chia hết cho 8.

== Global state
`static mut` rất dễ sai và Rust 2024 cảnh báo khi tạo reference tới nó. `AtomicPtr` với `Ordering::Relaxed` là lựa chọn gọn. Lab chạy single thread, atomic ở đây *không* làm allocator thread-safe.

== FFI
- `#[repr(C)]` cố định layout của `team_t`.
- `#[unsafe(no_mangle)]` giữ nguyên tên symbol cho linker.
- `unsafe extern "C"` khai báo function của `memlib.c`.
- `crate-type = ["staticlib"]` sinh ra `libmm.a`.
- `panic = "abort"` để panic không unwind xuyên qua C.

== Integer overflow
`size` đến từ caller và có thể gần `usize::MAX`. Dùng `checked_add` khi tính `asize`, và `u32::try_from` khi ghi header. Trả về NULL thay vì wrap.

= Testing và debugging

== Heap checker
Viết `check_heap` và gọi sau mỗi operation trong lúc debug. Các invariant:
+ Prologue và epilogue còn nguyên.
+ Mọi payload aligned 8, mọi size là bội của 8 và không nhỏ hơn block tối thiểu (trừ prologue, epilogue).
+ Header khớp footer ở block có footer.
+ Không có hai block free liền nhau.
+ Mọi block nằm trong `[mem_heap_lo, mem_heap_hi]`.
+ Số block free đếm khi duyệt heap bằng số node trong free list.
+ Mọi node trong list đang free, đúng size class, và `succ.pred` trỏ ngược lại.

== Trace file
Bốn dòng đầu là: suggested heap size, số id, số operation, weight. Mỗi dòng sau là một operation:
```text
a 0 512    # allocate 512 bytes as id 0
r 0 640    # realloc id 0 to 640 bytes
f 0        # free id 0
```
Phần sau dấu `#` chỉ để giải thích ở đây, không có trong file thật. Hãy tự viết trace nhỏ để tái hiện từng case của coalesce.

== Flag của mdriver
#table(columns: (auto, 1fr),
  [`-f file`], [Chạy một trace],
  [`-t dir`], [Chỉ định thư mục trace],
  [`-v`, `-V`], [In chi tiết từng trace và thông tin debug.],
  [`-l`], [Chạy thêm libc malloc để so sánh.],
)

== gdb và profiling
```sh
gdb --args ./mdriver -f handout/short1-bal.rep
# inside gdb
break mm_free
run
set language c
x/8wx (char *)p - 4    # header and the first payload words

# outside gdb
perf record -g ./mdriver -t traces/
perf report
```
Lệnh `perf` chạy ngoài gdb. Trong VM emulation, số đo thời gian chỉ nên dùng để so sánh tương đối giữa hai phiên bản của bạn.

== Triệu chứng và nguyên nhân
#table(columns: (1fr, 1.4fr),
  [*Triệu chứng*], [*Kiểm tra*],
  [Segfault sau nhiều operation], [Header/footer lệch, free list còn node đã allocated.],
  [Payload overlap], [Split sai size, quên đánh dấu allocated.],
  [Payload không aligned], [Padding đầu heap, số word chứa list head.],
  [Realloc mất dữ liệu], [Copy size sai, region overlap],
  [Ran out of memory], [Không coalesce, không tìm thấy block đã free.],
  [Chỉ lỗi ở trace thứ hai], [`mm_init` không reset global],
)

= Lộ trình thực hiện
#table(columns: (auto, 1fr, 1fr),
  [*Bước*], [*Việc làm*], [*Xong khi*],
  [1], [Implicit list, first fit, boundary tags], [Mọi trace chạy đúng],
  [2], [`check_heap`], [Bắt được lỗi bạn cố tình chèn vào.],
  [3], [Explicit list, LIFO], [Throughput tăng rõ],
  [4], [Segregated lists], [Fit nhanh và utilization tốt hơn.],
  [5], [Bỏ footer allocated, realloc tại chỗ, tinh chỉnh.], [Điểm không còn tăng đáng kể],
)

== Câu hỏi tự kiểm tra
+ Vì sao `free` không cần tham số size?
+ Request 17 byte tạo block bao nhiêu byte?
+ Nếu bỏ prologue, `coalesce` cần thêm kiểm tra gì?
+ Vì sao bỏ footer của allocated block vẫn coalesce được?
+ Vì sao allocator này không thể compaction?

#note[*Đáp án ngắn.* (1) Size nằm trong header. (2) `round_up(17 + 8, 8) = 32`. (3) Kiểm tra block hiện tại có phải block đầu tiên. (4) Bit `prev_alloc` cho biết khi nào được đọc footer phía trước. (5) Chương trình đang giữ address của payload.]

#v(1em)
*Đọc thêm:* Bryant và O'Hallaron, _Computer Systems: A Programmer's Perspective_, 3rd edition, chương 9.9. Wilson và cộng sự, _Dynamic Storage Allocation: A Survey and Critical Review_ (1995).
