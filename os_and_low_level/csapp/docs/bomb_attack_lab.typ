#set document(title: "CS:APP chương 3: x86-64 asm, GDB, Bomb Lab, Attack Lab")
#set page(paper: "a4", margin: (x: 2cm, y: 2.2cm), numbering: "1")
#set text(font: ("Libertinus Serif", "DejaVu Serif"), size: 10.5pt, lang: "vi")
#set par(justify: true)
#set heading(numbering: "1.1")
#show heading: set block(above: 1.3em, below: 0.8em)
#show raw: set text(font: "DejaVu Sans Mono", size: 8.8pt)
#show raw.where(block: true): it => block(width: 100%, inset: (left: 10pt, y: 4pt), stroke: (left: 1pt + gray), it)
#set table(stroke: 0.5pt + gray, inset: 5pt)

#let note(title, body) = block(width: 100%, inset: (left: 10pt, right: 8pt, y: 8pt), fill: luma(244), stroke: (left: 2.5pt + black))[
  *#title* \
  #body
]

#align(center)[
  #text(17pt, weight: "bold")[CS:APP chương 3: x86-64 asm, GDB, Bomb Lab, Attack Lab]
]

#outline(depth: 1)

= Big picture

Compiler biến source code C thành assembly (asm). Assembler biến asm thành machine code (các byte). CPU chỉ chạy byte. Disassembler (`objdump`, GDB) dịch ngược byte thành asm, nhưng tên local variable, type và comment đã mất.

```bash
gcc -Og -S sum.c        # C -> asm (sum.s)
gcc -Og -c sum.c        # C -> object file (sum.o)
objdump -d sum.o        # machine code -> asm
```

Ở mức asm, máy chỉ có vài thứ sau:

- *Register*: các ô nhớ 64-bit nằm trong CPU, truy cập rất nhanh.
- *Memory*: một mảng byte lớn, đánh số bằng address.
- *`%rip`* (program counter): address của instruction sẽ chạy tiếp theo.
- *Condition codes*: các flag 1-bit lưu tính chất của phép tính gần nhất.

== Memory layout của một process

#let region(name, desc, color) = (
  table.cell(fill: color)[*#name*], [#desc],
)
#align(center, table(
  columns: (4cm, 9.5cm),
  align: left,
  table.header([*Vùng (address cao ở trên)*], [*Nội dung*]),
  ..region("stack", [Return address, local variable. Grow *xuống* address thấp.], rgb("#ffd6a5")),
  ..region("shared libs", [`libc` và các thư viện khác.], rgb("#e2d4f0")),
  ..region("heap", [`malloc`. Grow lên address cao.], rgb("#caffbf")),
  ..region("data / bss", [Global và static variable.], rgb("#bde0fe")),
  ..region("text", [Machine code, chỉ đọc.], rgb("#ffadad")),
))

== Data size và endianness

#table(
  columns: (auto, auto, auto, auto),
  table.header([*C type*], [*Tên trong asm*], [*Suffix*], [*Byte*]),
  [`char`], [byte], [`b`], [1],
  [`short`], [word], [`w`], [2],
  [`int`], [double word], [`l`], [4],
  [`long`, pointer], [quad word], [`q`], [8],
)

x86-64 là *little-endian*: byte thấp nhất nằm ở address thấp nhất. Giá trị `0x00000000004011a6` nằm trong memory theo thứ tự `a6 11 40 00 00 00 00 00`. Điều này rất quan trọng trong Attack Lab.

= Register

#table(
  columns: (auto, auto, auto, auto, 1fr),
  table.header([*64-bit*], [*32-bit*], [*16-bit*], [*8-bit*], [*Vai trò theo convention*]),
  [`%rax`], [`%eax`], [`%ax`], [`%al`], [Return value],
  [`%rbx`], [`%ebx`], [`%bx`], [`%bl`], [Callee-saved],
  [`%rcx`], [`%ecx`], [`%cx`], [`%cl`], [Argument 4],
  [`%rdx`], [`%edx`], [`%dx`], [`%dl`], [Argument 3],
  [`%rsi`], [`%esi`], [`%si`], [`%sil`], [Argument 2],
  [`%rdi`], [`%edi`], [`%di`], [`%dil`], [Argument 1],
  [`%rbp`], [`%ebp`], [`%bp`], [`%bpl`], [Callee-saved, có thể làm frame pointer],
  [`%rsp`], [`%esp`], [`%sp`], [`%spl`], [Stack pointer],
  [`%r8`], [`%r8d`], [`%r8w`], [`%r8b`], [Argument 5],
  [`%r9`], [`%r9d`], [`%r9w`], [`%r9b`], [Argument 6],
  [`%r10`, `%r11`], [`%r10d`], [`%r10w`], [`%r10b`], [Caller-saved],
  [`%r12` đến `%r15`], [`%r12d`], [`%r12w`], [`%r12b`], [Callee-saved],
)

- *Callee-saved* (`%rbx`, `%rbp`, `%r12` đến `%r15`): function được gọi phải khôi phục giá trị cũ trước khi `ret`.
- *Caller-saved* (các register còn lại, trừ `%rsp`): giá trị có thể bị mất sau một `call`.
- Ghi vào register 32-bit sẽ *xóa về 0* 32 bit cao. Ghi vào 8-bit hoặc 16-bit thì giữ nguyên các bit còn lại.

= Syntax của asm (AT&T)

CS:APP, GDB và `objdump` mặc định dùng AT&T syntax. Thứ tự là `op source, destination`.

== Operand

#table(
  columns: (auto, auto, 1fr),
  table.header([*Dạng*], [*Ví dụ*], [*Ý nghĩa*]),
  [Immediate], [`$0x10`], [Hằng số 16],
  [Register], [`%rax`], [Giá trị trong `rax`],
  [Absolute], [`0x402400`], [`M[0x402400]`],
  [Indirect], [`(%rax)`], [`M[rax]`],
  [Displacement], [`8(%rsp)`], [`M[rsp + 8]`],
  [Scaled index], [`(%rdi,%rsi,4)`], [`M[rdi + 4*rsi]`],
  [Đầy đủ], [`0x8(%rdi,%rsi,4)`], [`M[rdi + 4*rsi + 8]`],
)

Công thức chung là `D(Rb, Ri, S)` = `D + Rb + S*Ri`, với `S` là 1, 2, 4 hoặc 8.

== Data movement

```asm
mov    %rdi, %rax            # rax = rdi
mov    (%rdi), %rax          # load:  rax = *rdi
mov    %rax, (%rsi)          # store: *rsi = rax
movl   $1, 4(%rsp)           # store a 4-byte 1 at rsp+4
movzbl (%rdi), %eax          # load 1 byte, zero-extend to 32 bits
movslq %edi, %rax            # sign-extend 32 bits to 64 bits
lea    4(%rdi,%rdi,2), %rax  # rax = 3*rdi + 4 (no memory access)
push   %rbx                  # rsp -= 8, then *rsp = rbx
pop    %rbx                  # rbx = *rsp, then rsp += 8
```

#note[`mov` và `lea`][
  `mov 8(%rdi), %rax` *đọc memory* tại `rdi + 8`. `lea 8(%rdi), %rax` chỉ *tính* `rdi + 8`. Compiler hay dùng `lea` để làm phép cộng và nhân nhỏ.
]

== Arithmetic và logic

```asm
add  %rsi, %rax        # rax += rsi
sub  %rsi, %rax        # rax -= rsi  (dst = dst - src)
imul %rsi, %rax        # rax *= rsi
inc  %rax              # rax += 1
neg  %rax              # rax = -rax
and  $0xf, %eax        # keep the low 4 bits
xor  %eax, %eax        # idiom: eax = 0
shl  $2, %rax          # rax <<= 2
sar  $3, %rax          # arithmetic right shift (keeps the sign)
shr  $3, %rax          # logical right shift (fills with 0)
cltq                   # rax = sign-extend(eax)
```

= Condition codes và control flow

#table(
  columns: (auto, 1fr),
  table.header([*Flag*], [*Bật khi*]),
  [`ZF`], [Kết quả bằng 0.],
  [`SF`], [Kết quả âm (bit cao nhất bằng 1).],
  [`CF`], [Unsigned overflow (carry hoặc borrow).],
  [`OF`], [Signed overflow.],
)

`cmp a, b` tính `b - a` và chỉ set flag. `test a, b` tính `a & b` và chỉ set flag. `test %rax, %rax` là idiom để so `rax` với 0.

```asm
cmp  $5, %eax
jg   target            # jump if eax > 5 (read it as "eax compared to 5")
```

#table(
  columns: (auto, 1fr, auto, 1fr),
  table.header([*Jump*], [*Điều kiện*], [*Jump*], [*Điều kiện*]),
  [`je` / `jz`], [bằng], [`jne` / `jnz`], [khác],
  [`jg`], [signed `>`], [`ja`], [unsigned `>`],
  [`jge`], [signed `>=`], [`jae`], [unsigned `>=`],
  [`jl`], [signed `<`], [`jb`], [unsigned `<`],
  [`jle`], [signed `<=`], [`jbe`], [unsigned `<=`],
  [`js`], [âm], [`jmp`], [luôn luôn],
)

Các họ `set*` (ghi 0 hoặc 1 vào 1 byte) và `cmov*` (conditional move) dùng cùng hậu tố điều kiện.

== Nhận diện loop

Loop là một *jump ngược* về address nhỏ hơn. Ví dụ tính tổng từ 1 đến `n`:

```asm
sum:
    mov  $0, %eax          # total = 0
    mov  $1, %edx          # i = 1
    jmp  .L2               # test the condition first
.L3:
    add  %edx, %eax        # total += i
    add  $1, %edx          # i += 1
.L2:
    cmp  %edi, %edx        # compare i with n
    jle  .L3               # loop while i <= n
    ret
```

Pseudo code tương ứng:

```python
def sum_to(n):              # n arrives in edi
    total = 0               # eax is also the return value
    i = 1                   # edx is the loop counter
    while i <= n:           # cmp + jle
        total += i
        i += 1
    return total
```

== Switch và jump table

`switch` có các case liên tiếp thường thành một *jump table*, tức một mảng code address.

```asm
cmp  $6, %edi
ja   .Ldefault             # unsigned compare also catches negative values
jmp  *.Ltable(,%rdi,8)     # goto table[rdi]
```

= Procedure và stack

- `call f` push address của instruction kế tiếp (*return address*) lên stack, rồi jump đến `f`.
- `ret` pop 8 byte ở đỉnh stack vào `%rip`. CPU *không kiểm tra* giá trị đó có đúng hay không.
- 6 argument đầu (integer hoặc pointer) đi qua `rdi, rsi, rdx, rcx, r8, r9`. Argument thứ 7 trở đi nằm trên stack.
- `sub $0x18, %rsp` cấp chỗ cho local variable. `add $0x18, %rsp` trả lại.

#align(center, table(
  columns: 8cm,
  align: center,
  [... frame của caller ...],
  table.cell(fill: rgb("#ffadad"))[*return address* (8 byte)],
  table.cell(fill: rgb("#e2d4f0"))[saved register (nếu có)],
  table.cell(fill: rgb("#ffd6a5"))[canary (nếu có)],
  table.cell(fill: rgb("#caffbf"))[local variable, buffer],
  [$arrow.t$ `%rsp` (address thấp)],
))

*Stack canary*: compiler đặt một giá trị ngẫu nhiên (đọc từ `%fs:0x28`) giữa buffer và return address. Trước `ret`, code so lại giá trị này. Nếu khác thì gọi `__stack_chk_fail`. Khi đọc Bomb Lab, bạn có thể bỏ qua đoạn này vì nó không thuộc logic của bài.

*Recursion* không có gì đặc biệt. Mỗi lần gọi có stack frame riêng. Giá trị cần giữ qua `call` được đặt trong callee-saved register hoặc trên stack.

= Data structure trong asm

#table(
  columns: (auto, 1fr),
  table.header([*Pattern*], [*Thường là*]),
  [`(%rbx,%rax,4)`], [Array `int`: `a[i]`.],
  [`mov 0x8(%rbx), %rbx` trong loop], [Đi theo linked list: `p = p->next`.],
  [Offset cố định `0x0`, `0x8`, `0x10`], [Field của struct hoặc node của tree.],
  [`movzbl` rồi `test %al, %al`], [Duyệt string đến null byte.],
)

Struct có *alignment*: field kích thước K thường nằm ở offset chia hết cho K, nên có thể có padding giữa các field.

= GDB

== Khởi động

```bash
uname -m                      # must print x86_64
sudo apt install gdb build-essential   # Debian
objdump -d bomb > bomb.asm    # full disassembly
objdump -t bomb | less        # symbol table
strings bomb | less           # printable strings
gdb -q ./bomb
```

== Lệnh chính

#table(
  columns: (auto, 1fr),
  table.header([*Lệnh*], [*Tác dụng*]),
  [`break phase_1`, `b *0x400ee4`], [Đặt breakpoint ở function hoặc address.],
  [`info breakpoints`, `delete 2`], [Xem và xóa breakpoint.],
  [`run`, `run psol.txt`], [Chạy program, có thể kèm argument.],
  [`continue` (`c`)], [Chạy đến breakpoint kế tiếp.],
  [`stepi` (`si`)], [Chạy 1 instruction, *đi vào* `call`.],
  [`nexti` (`ni`)], [Chạy 1 instruction, *bước qua* `call`.],
  [`finish`], [Chạy đến khi function hiện tại return.],
  [`disas`, `disas phase_2`], [Disassemble function. Dấu `=>` là instruction sắp chạy.],
  [`info registers`, `p $rax`], [Xem register. Trong GDB dùng `$`, không dùng `%`.],
  [`p/x $rsp`, `p/d $eax`, `p $_siginfo`], [In theo hex, decimal, hoặc xem thông tin signal.],
  [`display/i $pc`], [Tự in instruction kế tiếp sau mỗi lần dừng.],
  [`bt`], [Backtrace.],
  [`layout asm`, `layout regs`], [TUI mode. `Ctrl-x a` để thoát, `Ctrl-l` để vẽ lại.],
  [`kill`, `quit`], [Dừng process, thoát GDB.],
)

== Đọc memory bằng `x`

Cú pháp là `x/NFU address`. `N` là số lượng. `F` là format (`x` hex, `d` decimal, `c` char, `s` string, `i` instruction). `U` là unit (`b` 1, `h` 2, `w` 4, `g` 8 byte).

```text
x/s  $rdi          # string pointed to by argument 1
x/6dw $rsp         # six ints at the top of the stack
x/4gx $rsp         # four 8-byte values in hex
x/40bx $rsp        # 40 raw bytes (check your buffer)
x/5i $pc           # next five instructions
x/s  0x402400      # constant string (example address)
```

Trong GDB, chữ `w` nghĩa là 4 byte. Trong asm, suffix `w` nghĩa là 2 byte.

== File `.gdbinit`

Lưu các lệnh lặp lại vào một file và chạy `gdb -q -x cmds.gdb ./bomb`.

```text
break explode_bomb
break phase_1
display/i $pc
```

= Bomb Lab

Bomb là một binary gồm nhiều *phase*. Mỗi phase đọc một dòng input. Input sai sẽ gọi `explode_bomb`. Nhiệm vụ của bạn là reverse engineer để tìm input đúng.

== Workflow cho mỗi phase

+ Đặt `break explode_bomb` *trước khi* `run`. Khi dừng ở đó, dùng `kill`.
+ `disas phase_N` và đọc lướt: có những `call` nào, có loop hay jump table không.
+ Nếu có `sscanf`, xem format string bằng `x/s` tại address được đưa vào `%rsi`. Format này cho biết input gồm những gì.
+ Tìm mọi đường dẫn đến `explode_bomb`. Mỗi `cmp`/`test` đứng trước là một *ràng buộc* của input.
+ Chạy với input thử, dùng `ni` và xem register ngay trước mỗi `cmp`.
+ Viết lại logic thành pseudo code, rồi giải ngược.
+ Ghi đáp án đúng vào `psol.txt` (mỗi phase một dòng) và chạy `run psol.txt`.

#note[Cẩn thận][
  Nếu bomb của bạn gửi điểm về server của trường, mỗi lần nổ có thể bị trừ điểm. Bản self-study không cần server, nhưng vẫn nên tập thói quen đặt breakpoint ở `explode_bomb`.
]

== Ví dụ đọc (không lấy từ bomb thật)

```asm
check:
    sub    $0x8, %rsp
    call   strlen              # rdi already holds the input string
    cmp    $0x4, %rax
    je     .Lok
    call   explode_bomb
.Lok:
    add    $0x8, %rsp
    ret
```

```python
def check(s):                  # s arrives in rdi
    if len(s) != 4:            # cmp $0x4 + je
        explode_bomb()
```

= Attack Lab

== Concept: buffer overflow

`getbuf` cấp một buffer trên stack rồi gọi `Gets`. Giống `gets`, `Gets` *không kiểm tra độ dài*. Input dài hơn buffer sẽ ghi tiếp lên address cao hơn và đè lên return address. Khi `ret` chạy, `%rip` nhận giá trị do bạn chọn.

#table(
  columns: (auto, auto, 1fr),
  table.header([*Target*], [*Level*], [*Kỹ thuật*]),
  [`ctarget`], [1, 2, 3], [Code injection. Level 1 chỉ đổi return address. Level 2 và 3 còn chạy code do bạn đưa vào stack.],
  [`rtarget`], [2, 3], [ROP (return-oriented programming).],
)

== Code injection và ROP

- *Code injection*: đặt machine code vào buffer, rồi cho return address trỏ về buffer đó.
- *Stack randomization* (ASLR) làm address của stack thay đổi mỗi lần chạy. *NX bit* làm stack không execute được. `rtarget` bật cả hai.
- *ROP*: không thêm code mới. Bạn ghép các đoạn code có sẵn kết thúc bằng `ret` (byte `c3`), gọi là *gadget*. Stack chứa một chuỗi address và data. Mỗi `ret` nhảy sang gadget kế tiếp.
- Instruction x86 có độ dài thay đổi, nên nhảy vào *giữa* một instruction có thể ra một instruction khác. Writeup có bảng encoding để tìm gadget trong khoảng `start_farm` đến `end_farm`.

== Tạo input

Exploit chứa byte không gõ được, nên viết dưới dạng hex rồi chuyển bằng `hex2raw`. Layout dưới đây chỉ minh họa, *kích thước và address phải tự tìm* từ `disas getbuf`.

```text
00 00 00 00 00 00 00 00   /* padding: fill the buffer */
00 00 00 00 00 00 00 00
88 77 66 55 44 33 22 11   /* new return address, little-endian */
```

```bash
./hex2raw < ans.txt > raw.bin
./ctarget -q -i raw.bin          # -q: do not contact the grading server
gdb -q ./ctarget                 # then: run -q -i raw.bin
```

Lấy byte của instruction bằng cách assemble rồi disassemble:

```bash
gcc -c inject.s && objdump -d inject.o
```

- Input không được chứa byte `0x0a` (newline), vì `Gets` sẽ dừng ở đó.
- Trong inject code, dùng `ret` để chuyển control, tránh tự encode `jmp`/`call`.
- Nhớ phân biệt `$0x1234` (giá trị) và `0x1234` (đọc memory tại address đó).
- Khi một function khác được gọi, nó dùng vùng stack bên dưới `%rsp` và có thể đè data của bạn. Hãy nghĩ kỹ về vị trí đặt string.

== Debug exploit

```text
break getbuf
run -q -i raw.bin
disas                  # find the instruction right after "call Gets"
break *ADDRESS         # replace ADDRESS with that value
continue
x/10gx $rsp            # inspect the buffer and the return address
si                     # step through ret into your code or gadget
```

= Checklist tự kiểm tra

- Giải thích được `mov (%rdi,%rsi,8), %rax` và `lea (%rdi,%rsi,8), %rax`.
- Biết argument thứ 1 đến thứ 6 nằm ở register nào.
- Nhìn `cmp` + `ja` hiểu đó là unsigned compare.
- Vẽ được stack frame và chỉ ra return address.
- Dùng được `break`, `si`, `ni`, `x/s`, `x/gx` mà không cần tra.

Đọc thêm: CS:APP mục 3.1 đến 3.11 và writeup chính thức của hai lab.
