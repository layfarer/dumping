#set document(title: "Linux Memory: Cache và Virtual Memory")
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

#align(center)[
  #text(size: 22pt, weight: "bold")[Linux Memory: Cache và Virtual Memory]
  #v(2pt)
  #text(size: 11pt, fill: luma(80))[Tài liệu học theo chủ đề Memory Hierarchy (chương 6) và Virtual Memory (chương 9) của CSAPP, ấn bản 3.]
]
#v(8pt)
#note[Cách đọc][Phần 1 đến 3 nói về hardware và cache. Phần 4 đến 7 nói về virtual memory. Phần 8 gồm công cụ Linux, bảng thuật ngữ và bài tập. Những nội dung nằm ngoài CSAPP được ghi là "mở rộng". Các con số về latency và kích thước là giá trị điển hình, chỉ dùng để so sánh bậc độ lớn.]
#outline(title: "Mục lục", depth: 2, indent: 1.2em)

= Storage technology và locality

== Vấn đề cốt lõi: processor-memory gap
CPU thực thi một instruction trong chưa đến 1 ns, nhưng một lần đọc DRAM tốn khoảng 50 đến 100 ns. Khoảng cách này gọi là *processor-memory gap*. Nếu mỗi lần truy cập đều phải chờ DRAM, CPU sẽ *stall* phần lớn thời gian. Cache ra đời để che khoảng cách đó, và nó hoạt động được nhờ một tính chất của chương trình gọi là *locality*.

== SRAM và DRAM
*RAM* (Random Access Memory) cho phép truy cập một vị trí bất kỳ. RAM là *volatile*, nghĩa là mất dữ liệu khi mất điện. Có hai loại chính.

- *SRAM* (Static RAM) lưu mỗi bit trong một cell thường gồm 6 transistor. Cell giữ nguyên trạng thái khi còn điện. SRAM nhanh nhưng đắt và tốn diện tích, nên được dùng làm cache.
- *DRAM* (Dynamic RAM) lưu mỗi bit bằng 1 capacitor và 1 transistor. Capacitor bị rò điện, nên DRAM phải được *refresh* định kỳ (thường trong chu kỳ vài chục ms). DRAM rẻ và dày hơn, nên được dùng làm *main memory*.

=== Tổ chức bên trong DRAM
DRAM chip chia thành các *supercell*, sắp thành ma trận row và column. *Memory controller* gửi địa chỉ làm hai bước. Bước đầu là *RAS* (Row Access Strobe) chọn row và chép cả row vào *row buffer*. Bước sau là *CAS* (Column Access Strobe) chọn column trong row buffer. Truy cập tiếp một địa chỉ trong cùng row (*row buffer hit*) nhanh hơn, nên spatial locality có lợi ngay cả ở tầng DRAM.

Nhiều chip ghép thành một *memory module* (ví dụ DIMM) để đọc song song một word 64 bit. Các cải tiến gồm *SDRAM* (đồng bộ với clock) và *DDR SDRAM* (truyền dữ liệu ở cả hai cạnh clock).

=== Bus transaction
CPU trao đổi dữ liệu với main memory qua *bus*. Một lần đọc (*read transaction*) gồm: CPU đặt địa chỉ lên bus, memory đọc dữ liệu và đặt lên bus, CPU nhận dữ liệu vào register. *Write transaction* đi theo chiều gửi cả địa chỉ và dữ liệu tới memory. Trên CPU hiện đại, memory controller thường nằm ngay trong chip.

== Nonvolatile storage
*ROM*, *flash memory*, *SSD* và *disk* giữ dữ liệu khi mất điện. Chương trình lưu trong ROM hoặc flash để khởi động máy gọi là *firmware*.

=== Disk
Disk gồm các *platter*. Mỗi mặt chia thành *track*, mỗi track chia thành *sector* (truyền thống là 512 byte). Tập track cùng bán kính trên mọi mặt là *cylinder*. Thời gian truy cập một sector gồm ba phần.

#tb((auto, 1fr), [Thành phần], [Ý nghĩa],
 [*Seek time*], [Thời gian di chuyển đầu đọc tới đúng track.],
 [*Rotational latency*], [Thời gian chờ sector quay tới đầu đọc. Trung bình bằng nửa vòng quay.],
 [*Transfer time*], [Thời gian đọc sector khi nó lướt qua đầu đọc.])

Ví dụ với disk 7200 RPM, seek trung bình 9 ms, 400 sector mỗi track. Một vòng quay mất 8.33 ms. Rotational latency trung bình là 4.17 ms và transfer time là 0.021 ms. Tổng cộng khoảng 13.19 ms. Gần như toàn bộ chi phí nằm ở việc tìm tới sector đầu tiên, nên đọc tuần tự rẻ hơn đọc ngẫu nhiên rất nhiều.

*DMA* (Direct Memory Access) cho phép device chép dữ liệu thẳng vào main memory mà không cần CPU chép từng word. Khi xong, device gửi *interrupt* cho CPU.

=== SSD
SSD dựng trên flash memory. Dữ liệu được đọc và ghi theo *page* (khoảng 4 đến 16 KB), nhưng chỉ xóa được theo *erase block* (hàng trăm KB đến vài MB). Một page phải được xóa trước khi ghi lại. *FTL* (Flash Translation Layer) ánh xạ logical block sang vị trí vật lý, thực hiện *garbage collection* và *wear leveling*. Vì vậy random write thường chậm hơn sequential write. Lưu ý page của SSD khác với page của virtual memory.

== Locality
*Principle of locality* là xu hướng chương trình truy cập dữ liệu gần với dữ liệu vừa dùng, hoặc chính dữ liệu vừa dùng.

- *Temporal locality*: một vị trí vừa được truy cập có khả năng sớm được truy cập lại. Ví dụ biến `total` trong vòng lặp.
- *Spatial locality*: sau khi truy cập một vị trí, chương trình có khả năng truy cập các vị trí lân cận. Ví dụ duyệt array tuần tự.

Instruction cũng có locality. Thân vòng lặp nằm liên tiếp trong memory (spatial) và được chạy nhiều lần (temporal).

```python
def sum_vec(v):
    total = 0              # total: good temporal locality.
    for i in range(len(v)):
        total += v[i]      # v[i]: stride-1, good spatial locality.
    return total
```

#note[Stride][*Stride-k reference pattern* là truy cập mỗi phần tử thứ k của array. Stride càng lớn thì spatial locality càng kém. Code Python ở đây chỉ đóng vai pseudo code, giả định array liên tục như trong C. Python list thật chứa pointer tới object nên layout khác.]

C lưu array 2 chiều theo *row-major order*: các phần tử cùng row nằm cạnh nhau.

```python
def sum_rows(a, M, N):
    s = 0
    for i in range(M):
        for j in range(N):
            s += a[i][j]   # Row-wise: stride-1, fast.
    return s

def sum_cols(a, M, N):
    s = 0
    for j in range(N):
        for i in range(M):
            s += a[i][j]   # Column-wise: stride-N, slow for large arrays.
    return s
```

= Memory hierarchy và cache organization

== Memory hierarchy
Storage nhanh thì đắt trên mỗi byte, dung lượng nhỏ và tốn điện. Storage rẻ thì lớn nhưng chậm. *Memory hierarchy* xếp chúng thành nhiều tầng, trong đó tầng $k$ là cache cho tầng $k+1$.

#figure(caption: [Memory hierarchy. Latency là giá trị điển hình.])[
  #stack(spacing: 3pt,
    box(width: 34%, cell([L0: Register, dưới 1 ns], red1)),
    box(width: 46%, cell([L1: SRAM, khoảng 1 ns], orange1)),
    box(width: 58%, cell([L2: SRAM, khoảng 3 đến 5 ns], orange1)),
    box(width: 70%, cell([L3: SRAM, khoảng 10 đến 20 ns], orange1)),
    box(width: 82%, cell([L4: DRAM main memory, khoảng 50 đến 100 ns], green1)),
    box(width: 92%, cell([L5: SSD hoặc disk, khoảng 0.1 đến 10 ms], blue1)),
    box(width: 100%, cell([L6: Remote storage, phụ thuộc network], blue1)))
]

== Khái niệm caching chung
Dữ liệu được chuyển giữa hai tầng kề nhau theo đơn vị *block* (ở CPU cache còn gọi là *cache line*, thường 64 byte).

- *Cache hit*: dữ liệu cần tìm đã có ở tầng $k$.
- *Cache miss*: dữ liệu chưa có, phải lấy block từ tầng $k+1$. Nếu hết chỗ, một block cũ bị *evict* (block đó gọi là *victim*).
- *Replacement policy*: quy tắc chọn victim, ví dụ *random*, *LRU* (Least Recently Used) hoặc pseudo-LRU.
- *Placement policy*: quy tắc quy định block được phép nằm ở đâu.

=== Ba loại miss (3C)
#tb((auto, 1fr, 1fr), [Loại], [Nguyên nhân], [Cách giảm],
 [*Cold* (compulsory)], [Lần đầu truy cập block.], [Block lớn hơn, prefetching.],
 [*Conflict*], [Nhiều block tranh cùng một set dù cache còn chỗ.], [Tăng associativity, đổi layout hoặc padding.],
 [*Capacity*], [*Working set* lớn hơn cache.], [Blocking, giảm kích thước dữ liệu.])

*Thrashing* là tình trạng các block liên tục evict lẫn nhau.

=== Ai quản lý tầng nào
Compiler quản lý register. Hardware quản lý L1, L2, L3 và TLB. OS cùng MMU quản lý DRAM như cache cho disk. Application và filesystem quản lý các cache ở tầng cao hơn.

== Tổng quát về cache organization
Một cache được mô tả bởi bộ $(S, E, B, m)$: có $S = 2^s$ *set*, mỗi set có $E$ *line*, mỗi line chứa một block $B = 2^b$ byte, địa chỉ rộng $m$ bit. Mỗi line còn có *valid bit* và *tag*. Dung lượng dữ liệu là $C = S times E times B$. Địa chỉ được chia như sau, với $t = m - s - b$.

#figure(caption: [Chia địa chỉ cho cache.], fields((3fr, 2fr, 2fr),
  cell([Tag (t bit)], blue1), cell([Set index (s bit)], green1), cell([Block offset (b bit)], orange1)))

Một lần truy cập gồm ba bước.

+ *Set selection*: dùng set index chọn set.
+ *Line matching*: tìm line có valid bit bằng 1 và tag khớp.
+ *Word extraction*: dùng block offset lấy byte cần đọc trong block.

```python
def cache_read(addr, cache, s, b, E):
    offset = addr & ((1 << b) - 1)          # Low b bits.
    index = (addr >> b) & ((1 << s) - 1)    # Next s bits.
    tag = addr >> (s + b)                   # Remaining bits.
    for line in cache[index]:               # Hardware compares in parallel.
        if line.valid and line.tag == tag:
            return line.data[offset]        # Hit.
    victim = choose_victim(cache[index])    # Miss: invalid line first, else LRU.
    if victim.valid and victim.dirty:
        write_back(victim, index)           # Flush modified data.
    victim.data = fetch_block(addr - offset)
    victim.tag, victim.valid, victim.dirty = tag, True, False
    return victim.data[offset]
```

== Direct-mapped, set associative, fully associative
#tb((auto, auto, 1fr), [Loại], [Cấu hình], [Đặc điểm],
 [*Direct-mapped*], [$E = 1$], [Đơn giản, hit nhanh, dễ bị conflict miss.],
 [*E-way set associative*], [$1 < E < C \/ B$], [Cân bằng giữa conflict miss và chi phí so tag.],
 [*Fully associative*], [$S = 1$], [Không có set index. So mọi tag, chỉ hợp với cache nhỏ như TLB.])

=== Ví dụ trace một direct-mapped cache
Cho $m = 4$, $S = 4$, $E = 1$, $B = 2$. Vậy $b = 1$, $s = 2$, $t = 1$. Đọc lần lượt các địa chỉ 0, 1, 7, 8, 0.

#tb((auto, auto, auto, auto, auto, 1fr), [Địa chỉ], [Binary], [Tag], [Set], [Kết quả], [Giải thích],
 [0], [0000], [0], [0], [miss], [Cold miss. Nạp byte 0 và 1.],
 [1], [0001], [0], [0], [hit], [Spatial locality.],
 [7], [0111], [0], [3], [miss], [Cold miss. Nạp byte 6 và 7.],
 [8], [1000], [1], [0], [miss], [Evict block chứa byte 0 và 1.],
 [0], [0000], [0], [0], [miss], [Conflict miss, dù set 1 và 2 còn trống.])

=== Vì sao index lấy các bit ở giữa
Nếu lấy bit cao làm index, một vùng memory liên tục sẽ rơi vào cùng một set, và cache chỉ giữ được một phần nhỏ của array. Dùng bit giữa thì các block liền kề được rải qua các set khác nhau.

== Thrashing và padding
Xét `dot(x, y)` với cache direct-mapped. Nếu `x[i]` và `y[i]` luôn map vào cùng set, mỗi lần đọc `x[i]` evict block của `y`, và ngược lại. Kết quả là gần 100% miss dù spatial locality tốt. Thêm *padding* sau `x` để lệch set, hoặc dùng cache 2-way, sẽ giải quyết được.

```python
def dot(x, y):
    s = 0.0
    for i in range(len(x)):
        s += x[i] * y[i]   # x[i] and y[i] may map to the same set.
    return s
```

== Write policy
Khi ghi trúng (*write hit*):

- *Write-through*: ghi ngay xuống tầng dưới. Đơn giản nhưng tốn bus traffic.
- *Write-back*: chỉ ghi vào cache và bật *dirty bit*. Block được ghi xuống khi bị evict.

Khi ghi trượt (*write miss*):

- *Write-allocate*: nạp block vào cache rồi ghi. Thường đi với write-back.
- *No-write-allocate*: ghi thẳng xuống tầng dưới. Thường đi với write-through.

Khi viết code, nên giả định cache là write-back và write-allocate.

== Cache thật
L1 thường tách thành *i-cache* (instruction) và *d-cache* (data) để CPU đọc cả hai cùng lúc. L2 và L3 là *unified cache*. Ví dụ Intel Core i7 (Haswell) trong CSAPP:

#tb((auto, auto, auto, auto, auto), [Cache], [Dung lượng], [Associativity], [Latency (cycle)], [Phạm vi],
 [L1 i-cache], [32 KB], [8-way], [4], [Mỗi core],
 [L1 d-cache], [32 KB], [8-way], [4], [Mỗi core],
 [L2], [256 KB], [8-way], [10], [Mỗi core],
 [L3], [8 MB], [16-way], [40 đến 75], [Chung])

Block size là 64 byte ở mọi tầng. Với L1 d-cache: $S = 32768 \/ (8 times 64) = 64$, nên $s = 6$ và $b = 6$.

= Cache performance

== Metric
- *Miss rate*: số miss chia cho số lần truy cập. *Hit rate* bằng 1 trừ miss rate.
- *Hit time*: thời gian lấy dữ liệu khi hit.
- *Miss penalty*: thời gian cộng thêm khi miss.
- *AMAT* (Average Memory Access Time) = hit time + miss rate × miss penalty.

Ví dụ: L1 hit 4 cycle, L1 miss rate 5%, L2 hit 12 cycle, L2 miss rate 20%, DRAM 200 cycle. AMAT = 4 + 0.05 × (12 + 0.2 × 200) = 6.6 cycle. Nếu L1 miss rate tăng lên 10% thì AMAT là 9.2 cycle. Một thay đổi nhỏ ở miss rate ảnh hưởng rõ rệt.

== Ảnh hưởng của tham số
- Cache lớn hơn: miss rate giảm, hit time tăng.
- Block lớn hơn: tận dụng spatial locality, nhưng ít line hơn và miss penalty lớn hơn.
- Associativity cao hơn: ít conflict miss, nhưng phức tạp hơn và hit time có thể tăng.

== Memory mountain
*Memory mountain* là đồ thị *read throughput* theo hai trục: *size* của working set (temporal locality) và *stride* (spatial locality). Size vừa L1, L2 hoặc L3 tạo ra các bậc cao. Stride tăng làm throughput giảm cho đến khi mỗi truy cập rơi vào một block riêng.

#let bar(label, v, c) = (text(size: 9pt, label), box(width: v * 100%, height: 11pt, fill: c))
#figure(caption: [Read throughput tương đối theo working set, stride-1. Số liệu minh họa hình dạng, không phải kết quả đo.])[
  #grid(columns: (3.2cm, 1fr), row-gutter: 5pt, align: left + horizon,
    ..bar([Vừa trong L1], 1.0, rgb("#d9534f")),
    ..bar([Vừa trong L2], 0.72, rgb("#f0a030")),
    ..bar([Vừa trong L3], 0.5, rgb("#4f9d5b")),
    ..bar([Chỉ ở DRAM], 0.25, rgb("#3b78c2")))
]

== Matrix multiplication và loop order
Tính $C = A B$ với matrix $n times n$. Ba vòng lặp có thể đổi thứ tự mà vẫn đúng về mặt toán học. Giả sử element 8 byte, block 64 byte và $n$ rất lớn. Bảng ghi số miss trên mỗi iteration của inner loop.

#tb((auto, 1fr, auto), [Thứ tự], [Pattern trong inner loop], [Miss],
 [ijk, jik], [A theo row (0.125), B theo column (1.0).], [1.125],
 [jki, kji], [A theo column (1.0), C theo column (1.0).], [2.0],
 [kij, ikj], [B theo row (0.125), C theo row (0.125).], [0.25])

```python
def mm_ikj(A, B, C, n):
    for i in range(n):
        for k in range(n):
            r = A[i][k]                 # Reused across the inner loop.
            for j in range(n):
                C[i][j] += r * B[k][j]  # Both accesses are stride-1.
```

== Blocking (tiling)
*Blocking* chia matrix thành các *tile* nhỏ sao cho dữ liệu đang xử lý nằm vừa trong cache. Mục tiêu là tái sử dụng block trước khi nó bị evict. Chọn kích thước `bs` sao cho ba tile cùng vừa cache: $3 times "bs"^2 times 8 < C$. Với $C = 32$ KB, `bs` khoảng 32 là hợp lý.

```python
def mm_blocked(A, B, C, n, bs):
    for ii in range(0, n, bs):
        for kk in range(0, n, bs):
            for jj in range(0, n, bs):
                # Work on one bs x bs tile at a time.
                for i in range(ii, min(ii + bs, n)):
                    for k in range(kk, min(kk + bs, n)):
                        r = A[i][k]
                        for j in range(jj, min(jj + bs, n)):
                            C[i][j] += r * B[k][j]
```

== Viết cache-friendly code
+ Tối ưu *common case*, tập trung vào inner loop của hàm nóng.
+ Ưu tiên stride-1 và dữ liệu liên tục (array thay vì linked list rải rác).
+ Giữ biến tạm trong local variable để compiler đặt vào register.
+ Dùng blocking khi working set lớn hơn cache.
+ Cân nhắc *struct of arrays* thay cho *array of structs* khi chỉ đọc một vài field.

== Mở rộng: prefetching, coherence, false sharing
*Hardware prefetcher* phát hiện pattern tuần tự và nạp trước block. Đây là thêm một lý do stride-1 nhanh.

Trên multicore, mỗi core có L1 và L2 riêng. *Cache coherence protocol* (ví dụ *MESI* với bốn trạng thái Modified, Exclusive, Shared, Invalid) giữ cho các bản sao nhất quán. *False sharing* xảy ra khi hai thread ghi hai biến khác nhau nằm cùng một cache line, khiến line bị chuyển qua lại liên tục. Cách sửa là padding hoặc alignment theo cache line. Coherence khác với *memory consistency model*, là quy tắc về thứ tự mà các thao tác memory được quan sát.

= Virtual memory: nền tảng

== Physical và virtual addressing
Main memory là một array byte, mỗi byte có một *physical address* (PA). Với *virtual addressing*, CPU phát ra *virtual address* (VA), và *MMU* (Memory Management Unit) dịch VA sang PA bằng bảng do OS quản lý.

#figure(caption: [Đường đi của một memory access.], grid(columns: (1fr, auto, 1fr, auto, 1fr), column-gutter: 5pt, align: horizon,
  cell([CPU], blue1), [→ VA], cell([MMU], green1), [→ PA], cell([Cache / DRAM], orange1)))

*Address space* là tập địa chỉ. Virtual address space có $N = 2^n$ địa chỉ. Physical address space có $M = 2^m$ byte. Một object dữ liệu có thể có nhiều địa chỉ, mỗi địa chỉ thuộc một address space khác nhau.

VM giải quyết ba việc:

+ *Caching*: dùng DRAM làm cache cho dữ liệu trên disk.
+ *Memory management*: mỗi process có một address space thống nhất.
+ *Memory protection*: process này không phá được memory của process khác hoặc của kernel.

== VM như công cụ caching
Virtual memory chia thành *virtual page* (VP) kích thước $P = 2^p$ byte, thường 4 KB. Physical memory chia thành *physical page* (PP), còn gọi là *page frame*. Mỗi VP ở một trong ba trạng thái.

#tb((auto, 1fr), [Trạng thái], [Ý nghĩa],
 [*Unallocated*], [Chưa được cấp, không tốn chỗ trên disk.],
 [*Cached*], [Đã cấp và đang nằm trong DRAM.],
 [*Uncached*], [Đã cấp nhưng chưa nằm trong DRAM.])

Vì miss xuống disk cực đắt (hàng triệu cycle), DRAM cache được thiết kế với page lớn, *fully associative* (VP có thể nằm ở bất kỳ PP nào), replacement policy tinh vi và luôn dùng *write-back*.

== Page table
*Page table* là array các *PTE* (Page Table Entry) nằm trong memory, mỗi VP một entry. Ở dạng đơn giản, PTE gồm *valid bit* và địa chỉ.

#tb((auto, 1fr, 1fr), [Valid], [Address field], [Trạng thái],
 [1], [PPN trong DRAM], [Cached],
 [0], [Vị trí trên disk], [Uncached],
 [0], [Null], [Unallocated])

== Page hit và page fault
*Page hit*: PTE hợp lệ, MMU tạo PA và truy cập bình thường.

*Page fault*: PTE không cho phép hoàn tất truy cập, CPU phát sinh *exception* và kernel xử lý. Với trường hợp page chưa nằm trong DRAM:

```python
def page_fault_handler(vpn):
    frame = find_free_frame()
    if frame is None:
        victim = select_victim()           # Page replacement policy.
        if victim.dirty:
            swap_out(victim)               # Write back to disk.
        victim.pte.present = False
        frame = victim.frame
    load_page(vpn, frame)                  # Read from disk or zero-fill.
    page_table[vpn].ppn = frame
    page_table[vpn].present = True
    # The faulting instruction is restarted after return.
```

*Demand paging* là chỉ nạp page khi có truy cập đầu tiên. Vùng trên disk dùng để chứa page bị đẩy ra gọi là *swap space*. Chuyển page giữa disk và DRAM gọi là *swapping* hoặc *paging*.

#note[Minor và major fault (mở rộng)][*Minor fault* giải quyết được mà không cần đọc disk, ví dụ page đã có trong page cache hoặc cần cấp zero page. *Major fault* phải đọc disk nên chậm hơn rất nhiều.]

== Locality cứu vãn hiệu năng
*Working set* (hay *resident set* khi nói về phần đang nằm trong DRAM) là tập page chương trình đang tích cực dùng. Nếu working set vừa DRAM thì sau giai đoạn khởi động, page fault rất hiếm. Nếu vượt quá, hệ thống *thrashing*: liên tục swap in và swap out.

== VM như công cụ quản lý memory
Mỗi process có page table riêng. Nhiều VP có thể cùng trỏ tới một PP. Điều này giúp:

- *Linking* đơn giản: mọi process có cùng khuôn layout (code, data, heap, stack).
- *Loading* đơn giản: loader chỉ cần tạo PTE, dữ liệu được nạp khi dùng tới.
- *Sharing*: nhiều process dùng chung code của `libc` và kernel.
- *Allocation* đơn giản: các VP liên tục có thể nằm ở các PP rời rạc.

== VM như công cụ protection
PTE có thêm permission bit.

#tb((auto, auto, auto, auto, auto), [VP], [SUP], [READ], [WRITE], [PPN],
 [code], [no], [yes], [no], [PP 6],
 [data], [no], [yes], [yes], [PP 4],
 [kernel], [yes], [yes], [yes], [PP 2])

*SUP* yêu cầu chạy ở *kernel mode*. *XD* hoặc *NX* cấm thực thi code từ page. Vi phạm permission gây fault, và Linux thường gửi *SIGSEGV*, shell hiển thị *segmentation fault*.

= Address translation

== Thành phần địa chỉ
VA gồm *VPN* (Virtual Page Number) và *VPO* (Virtual Page Offset). PA gồm *PPN* và *PPO*. Offset không đổi khi dịch, nên VPO = PPO.

#figure(caption: [Dịch VPN sang PPN, giữ nguyên offset.], stack(spacing: 4pt,
  fields((3fr, 2fr), cell([VPN], blue1), cell([VPO (p bit)], orange1)),
  align(center)[↓ page table lookup #h(8em) ↓ copy],
  fields((3fr, 2fr), cell([PPN], green1), cell([PPO (p bit)], orange1))))

*PTBR* (Page Table Base Register, trên x86 là *CR3*) trỏ tới page table của process hiện tại.

Khi page hit, hardware tự làm toàn bộ: MMU tính địa chỉ PTE (*PTEA*), đọc PTE từ cache hoặc memory, tạo PA, rồi lấy dữ liệu. Khi page fault, có thêm exception, kernel handler và restart instruction.

== TLB
Đọc PTE cho mỗi lần truy cập là quá đắt. *TLB* (Translation Lookaside Buffer) là cache nhỏ bên trong MMU chứa các PTE gần đây. VPN được chia thành *TLBI* (index, $t$ bit thấp) và *TLBT* (tag, phần còn lại).

- *TLB hit*: có PPN ngay, không cần đọc page table.
- *TLB miss*: phải *page walk*, rồi nạp PTE vào TLB. Trên x86-64, hardware làm việc này.

Mỗi process có mapping riêng, nên khi *context switch* phải flush TLB hoặc gắn tag theo address space (*PCID* trên x86, *ASID* trên ARM). Khi kernel đổi mapping trên multicore, nó phải vô hiệu hóa entry ở các core khác (*TLB shootdown*, mở rộng).

*TLB reach* = số entry × page size. Với 64 entry và page 4 KB, TLB reach chỉ 256 KB.

== Multi-level page table
Với VA 48 bit, page 4 KB và PTE 8 byte, page table một tầng cần $2^36 times 8$ byte = 512 GiB cho mỗi process. *Multi-level page table* chia bảng thành cây. Nhánh nào không dùng thì không cần cấp phát. Chỉ bảng tầng 1 phải luôn nằm trong memory.

#figure(caption: [VA 48 bit với 4-level page table (x86-64).], fields((9fr, 9fr, 9fr, 9fr, 12fr),
  cell([VPN1 (9)], blue1), cell([VPN2 (9)], blue1), cell([VPN3 (9)], blue1), cell([VPN4 (9)], blue1), cell([VPO (12)], orange1)))

Mỗi bảng có 512 entry × 8 byte = 4 KB, vừa đúng một page. Trong Linux các tầng gọi là *PGD*, *PUD*, *PMD* và *PTE*. Mở rộng: Linux còn có tầng *P4D* cho 5-level paging (VA 57 bit).

```python
def translate(va, cr3):
    table = cr3                              # Physical address of level-1 table.
    for level in range(4):
        shift = 39 - 9 * level
        index = (va >> shift) & 0x1FF        # 9 bits per level.
        pte = read_phys(table + 8 * index)
        if not pte.present:
            raise PageFault(va)
        table = pte.base                     # Next table, or final frame.
    return table + (va & 0xFFF)              # Append page offset.
```

== Ví dụ end-to-end
Hệ thống nhỏ: VA 14 bit, PA 12 bit, page 64 byte. TLB 4-way, 4 set. L1 cache direct-mapped, 16 set, block 4 byte. Vậy VPO = 6 bit, VPN = 8 bit, PPN = 6 bit. Đọc VA `0x03D4`.

+ VA ở dạng binary là `00 0011 1101 0100`.
+ VPN = `0x0F`, VPO = `0x14`.
+ TLBI = 3, TLBT = `0x03`. Giả sử set 3 có entry hợp lệ với tag `0x03` và PPN `0x0D`. Đây là TLB hit.
+ PA = PPN ghép VPO = `0x354`.
+ Với cache: CO = 0 (2 bit thấp), CI = 5 (4 bit kế), CT = `0x0D`.
+ Nếu set 5 có line hợp lệ với tag `0x0D` thì L1 hit và trả về byte 0 của block. Nếu không thì đọc L2 hoặc memory.

== Kết hợp cache và VM
Đa số hệ thống đánh địa chỉ SRAM cache bằng physical address, nên nhiều process dùng chung block mà không lẫn lộn. PTE cũng là dữ liệu và có thể được cache trong L1, L2, L3.

L1 của Core i7 dùng kỹ thuật *VIPT* (virtually indexed, physically tagged). 12 bit VPO bằng đúng CI (6 bit) cộng CO (6 bit), nên CPU chọn set song song với việc tra TLB. Đó là lý do L1 32 KB được thiết kế 8-way.

== Case study: Core i7 và PTE
Core i7 trong CSAPP hỗ trợ VA 48 bit, PA 52 bit. L1 d-TLB có 64 entry, 4-way. L1 i-TLB có 128 entry, 4-way. L2 unified TLB có 512 entry, 4-way.

#tb((auto, 1fr), [Bit], [Ý nghĩa],
 [P], [Present trong physical memory.],
 [R/W], [Cho phép ghi hay chỉ đọc.],
 [U/S], [User mode có được truy cập không.],
 [WT, CD], [Cache policy: write-through, cache disabled.],
 [A], [Accessed, MMU bật khi truy cập. Kernel dùng để chọn victim.],
 [D], [Dirty, MMU bật khi ghi. Cho biết cần write-back.],
 [PS], [Page size, dùng cho huge page ở các tầng giữa.],
 [G], [Global, không bị flush khi đổi CR3.],
 [XD], [Execute disable.])

== Huge page (mở rộng)
x86-64 hỗ trợ page 2 MB và 1 GB. Huge page tăng TLB reach và rút ngắn page walk, nhưng dễ gây *internal fragmentation*. Linux có *hugetlbfs* (cấp phát tường minh) và *THP* (Transparent Huge Pages, tự động).

= Linux virtual memory và memory mapping

== Layout của một process
#figure(kind: image, caption: [Virtual address space của một Linux process, địa chỉ cao ở trên.])[
  #box(width: 70%, stack(spacing: 2pt,
    cell([Kernel virtual memory (user code không truy cập được)], red1),
    cell([User stack (mọc xuống), `%rsp`], orange1),
    cell([Memory-mapped region cho shared library và `mmap`], blue1),
    cell([Run-time heap (mọc lên), giới hạn bởi `brk`], green1),
    cell([`.bss` (uninitialized data)], blue1),
    cell([`.data` (initialized data)], blue1),
    cell([`.text` và `.rodata` (code, read-only data)], blue1),
    cell([Unmapped, bắt lỗi null pointer], luma(230))))
]

*ASLR* (Address Space Layout Randomization) đặt stack, heap và library ở vị trí ngẫu nhiên để chống tấn công.

== Kernel biểu diễn address space
Mỗi process có `task_struct`, trỏ tới `mm_struct`. `mm_struct` chứa `pgd` (địa chỉ page table tầng 1) và danh sách các *VMA* (`vm_area_struct`). Mỗi VMA là một vùng liên tục có cùng thuộc tính: `vm_start`, `vm_end`, `vm_prot`, `vm_flags`. CSAPP mô tả VMA nối bằng linked list. Mở rộng: từ kernel 6.1, Linux dùng *maple tree* thay cho linked list và red-black tree.

== Page fault trong Linux
Khi fault tại địa chỉ A, handler kiểm tra theo thứ tự.

```python
def handle_fault(mm, addr, access):
    vma = mm.find_vma(addr)
    if vma is None:                  # Address is in no area.
        send(SIGSEGV)                # Stack growth is a special case.
    elif access not in vma.prot:     # e.g. writing to .text.
        send(SIGSEGV)
    elif vma.is_cow and access == "write":
        copy_on_write(addr)          # Private copy, then retry.
    else:
        demand_page(vma, addr)       # Legal fault: load or zero-fill.
```

== Memory mapping
*Memory mapping* là gắn một virtual memory area với một *object* trên disk.

- *File-backed*: page được lấy từ một file, ví dụ executable hoặc shared library.
- *Anonymous*: không gắn với file, page đầu tiên được zero-fill (*demand-zero*). Dùng cho heap, stack, `.bss`.

Page anonymous đã bị sửa có thể được đẩy ra swap.

=== Shared object và private object
Với *shared object*, thay đổi của một process được các process khác nhìn thấy và được ghi về file. Với *private object*, Linux dùng *copy-on-write* (COW): ban đầu các process dùng chung PP được đánh dấu read-only. Khi một process ghi, fault xảy ra, kernel chép page đó và cho process ghi vào bản sao.

=== fork và execve
`fork` chép `mm_struct`, VMA và page table, đánh dấu các page private là COW. Vì vậy `fork` nhanh dù process lớn.

`execve` xóa các area cũ, map code và data của executable mới (private, file-backed), tạo `.bss`, heap, stack (demand-zero), map shared library, rồi đặt program counter vào entry point.

=== mmap
```c
void *mmap(void *start, size_t length, int prot, int flags, int fd, off_t offset);
int munmap(void *start, size_t length);
```

`prot` gồm `PROT_READ`, `PROT_WRITE`, `PROT_EXEC`, `PROT_NONE`. `flags` gồm `MAP_PRIVATE`, `MAP_SHARED`, `MAP_ANONYMOUS`. `mmap` trả về `MAP_FAILED` khi lỗi. `mmap` một file cho phép đọc nội dung như array mà không cần chép qua user buffer.

== Page cache, reclaim và OOM (mở rộng)
*Page cache* giữ nội dung file trong DRAM, nên `free` thấp chưa chắc là thiếu memory. Hãy xem cột `available`. Khi cần frame, kernel *reclaim* page theo cơ chế gần đúng LRU (ví dụ active/inactive list hoặc *MGLRU*). Linux cho phép *overcommit*: cấp virtual memory nhiều hơn khả năng thực. Khi thật sự cạn, *OOM killer* kết thúc một process.

= Dynamic memory allocation

== Heap và allocator
*Heap* là vùng demand-zero, đỉnh heap là con trỏ `brk`. *Allocator* quản lý heap thành các *block* ở trạng thái allocated hoặc free. *Explicit allocator* (`malloc`, `free`) yêu cầu chương trình tự giải phóng. *Implicit allocator* (*garbage collector*) tự làm.

`malloc` trả về con trỏ tới block chưa khởi tạo, được alignment (16 byte trên hệ 64 bit). `calloc` zero-fill. `realloc` đổi kích thước. Allocator xin thêm memory bằng `sbrk` hoặc `mmap`.

== Mục tiêu và fragmentation
Allocator cân bằng giữa *throughput* và *peak memory utilization*.

- *Internal fragmentation*: block lớn hơn payload do header, padding hoặc alignment.
- *External fragmentation*: tổng free đủ nhưng không có block liên tục đủ lớn.

== Implicit free list
Mỗi block gồm *header* (block size và allocated bit), payload, padding và có thể có *footer*. Do alignment, các bit thấp của size luôn bằng 0 nên được dùng để chứa flag.

#figure(caption: [Cấu trúc một heap block với boundary tag.], fields((1fr, 3fr, 1fr, 1fr),
  cell([Header], orange1), cell([Payload], green1), cell([Padding], luma(230)), cell([Footer], orange1)))

- *Placement policy*: *first fit* (block đầu tiên đủ lớn), *next fit* (tiếp từ vị trí lần trước), *best fit* (block vừa nhất).
- *Splitting*: tách phần dư thành free block mới.
- *Coalescing*: gộp các free block liền kề, có thể làm ngay (*immediate*) hoặc hoãn (*deferred*).
- *Boundary tag*: footer là bản sao header, giúp gộp với block phía trước trong $O(1)$.

```python
def malloc(size):
    need = align(size + HEADER + FOOTER, 16)
    for block in heap_blocks():              # First fit, linear in block count.
        if not block.allocated and block.size >= need:
            split_if_large(block, need)
            block.allocated = True
            return block.payload
    block = extend_heap(max(need, CHUNK))    # Ask the kernel for more.
    split_if_large(block, need)
    block.allocated = True
    return block.payload

def free(ptr):
    block = header_of(ptr)
    block.allocated = False
    coalesce(block)                          # Merge with free neighbours.
```

== Cấu trúc nâng cao
- *Explicit free list*: free block chứa pointer `pred` và `succ`, chỉ cần duyệt free block.
- *Segregated free list*: nhiều list theo *size class*. Gồm *simple segregated storage* và *segregated fit*.
- *Buddy system*: kích thước là lũy thừa của 2, gộp và tách rất nhanh. Linux dùng buddy allocator cho physical page, và *slab allocator* cho object nhỏ trong kernel (mở rộng).

== Garbage collection
Collector xem memory là đồ thị: *root node* (register, stack, global) và *heap node*. Node không còn *reachable* là garbage. *Mark and sweep* gồm pha *mark* đánh dấu mọi block reachable và pha *sweep* giải phóng block allocated chưa được đánh dấu. Với C, collector phải *conservative* vì không phân biệt chắc chắn pointer với integer.

== Memory bug thường gặp
#tb((auto, 1fr), [Bug], [Mô tả],
 [Dereference bad pointer], [Ví dụ truyền giá trị thay vì địa chỉ cho `scanf`.],
 [Uninitialized read], [Giả định `malloc` trả về memory toàn 0.],
 [Buffer overflow], [Ghi quá giới hạn buffer trên stack hoặc heap.],
 [Off-by-one], [Ghi thừa một phần tử, hay quên byte null của string.],
 [Sai pointer arithmetic], [Quên rằng phép cộng pointer tính theo kích thước kiểu.],
 [Use-after-free], [Dùng block đã giải phóng.],
 [Double free], [Giải phóng cùng block hai lần.],
 [Memory leak], [Quên `free`, process chạy lâu sẽ phình to.],
 [Trả về địa chỉ local], [Stack frame đã bị thu hồi khi hàm trả về.])

Công cụ phát hiện: *AddressSanitizer* (`-fsanitize=address`) và *Valgrind*.

= Công cụ, thuật ngữ và bài tập

== Quan sát trên Linux
#tb((auto, 1fr), [Lệnh], [Cho biết],
 [`lscpu`], [Kích thước các tầng cache.],
 [`getconf LEVEL1_DCACHE_LINESIZE`], [Cache line size.],
 [`getconf PAGESIZE`], [Page size.],
 [`cat /proc/<pid>/maps`], [Các VMA: địa chỉ, permission, file được map.],
 [`rg 'Vm|Rss' /proc/<pid>/status`], [Virtual size và resident set size.],
 [`cat /proc/<pid>/smaps_rollup`], [RSS, PSS, shared, private, swap.],
 [`free -h`], [Memory, page cache và swap toàn hệ thống.],
 [`vmstat 1`], [Cột `si` và `so` cho biết swap in và swap out.],
 [`perf stat -e cache-misses,page-faults <cmd>`], [Đếm sự kiện. Tên event phụ thuộc CPU.],
 [`valgrind --tool=cachegrind <cmd>`], [Mô phỏng cache và đếm miss theo dòng code.])

*RSS* tính cả page shared, còn *PSS* chia đều page shared cho các process dùng chung.

== Glossary
#tb((auto, 1fr), [Term], [Giải thích ngắn],
 [AMAT], [Thời gian truy cập memory trung bình.],
 [Anonymous memory], [Memory không gắn với file.],
 [Associativity], [Số line trong mỗi set.],
 [Block / cache line], [Đơn vị chuyển dữ liệu giữa hai tầng.],
 [Coalescing], [Gộp các free block liền kề.],
 [Context switch], [Kernel chuyển CPU sang process hoặc thread khác.],
 [COW], [Chỉ chép page khi có thao tác ghi.],
 [Demand paging], [Chỉ nạp page khi được truy cập.],
 [Dirty bit], [Đánh dấu dữ liệu đã bị sửa.],
 [Fragmentation], [Memory bị lãng phí do cách cấp phát.],
 [MMU], [Hardware dịch VA sang PA.],
 [Page / frame], [Đơn vị cố định của virtual và physical memory.],
 [Page fault], [Exception khi việc dịch địa chỉ không hoàn tất được.],
 [PTE], [Entry mô tả mapping và permission của một page.],
 [Swap], [Vùng trên disk chứa page bị đẩy khỏi DRAM.],
 [Thrashing], [Liên tục evict và nạp lại, hiệu năng sụp đổ.],
 [TLB], [Cache cho PTE.],
 [VMA], [Vùng virtual memory liên tục cùng thuộc tính.],
 [Working set], [Tập dữ liệu đang được dùng tích cực.])

== Bài tập
+ Cache 32 KB, 8-way, block 64 byte, địa chỉ 48 bit. Tính $S$, $s$, $b$, $t$.
+ Array `int` 4 byte, block 64 byte, array lớn hơn cache rất nhiều. Miss rate của stride-1 và stride-16 là bao nhiêu?
+ Hit time 1 cycle, miss penalty 100 cycle. So sánh AMAT khi hit rate là 97% và 99%.
+ VA 32 bit, page 4 KB, PTE 4 byte. Page table một tầng lớn bao nhiêu?
+ Sau `fork`, child ghi vào một biến global. Điều gì xảy ra?
+ Tại sao `malloc` 1 GB thành công ngay mà RSS gần như không tăng?

=== Đáp án
+ $S = 32768 \/ (8 times 64) = 64$. Vậy $s = 6$, $b = 6$, $t = 48 - 12 = 36$.
+ Stride-1 là $1\/16 = 6.25%$. Stride-16 là 100%, bỏ qua prefetcher.
+ 97% cho AMAT = 1 + 0.03 × 100 = 4 cycle. 99% cho 2 cycle. Hit rate tăng 2 điểm làm AMAT giảm một nửa.
+ Có $2^20$ PTE × 4 byte = 4 MB cho mỗi process.
+ Page được đánh dấu COW nên CPU phát sinh fault. Kernel chép page, cập nhật PTE của child thành writable, rồi chạy lại instruction. Parent vẫn thấy giá trị cũ.
+ Allocator dùng `mmap` cho request lớn, kernel chỉ tạo VMA. Physical page được cấp khi chương trình chạm tới từng page.

== Đọc thêm
- Bryant và O'Hallaron, _Computer Systems: A Programmer's Perspective_, ấn bản 3, chương 6 và 9.
- Ulrich Drepper, _What Every Programmer Should Know About Memory_.
- Linux kernel documentation, mục Memory Management.
