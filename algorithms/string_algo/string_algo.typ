#set document(title: "String Algorithms")
#set page(paper: "a4", margin: (x: 2.2cm, y: 2.2cm), numbering: "1")
#set text(font: "Libertinus Serif", size: 11pt, lang: "vi", fill: black)
#set par(justify: true, leading: 0.7em)
#set heading(numbering: "1.1")
#show heading: it => block(above: 1.4em, below: 0.9em, it)
#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  it
}
#set table(stroke: 0.5pt + black, inset: 6pt)
#show table.cell.where(y: 0): strong
#set list(indent: 1em)
#set enum(indent: 1em)

#show raw: set text(font: "DejaVu Sans Mono")
#show raw.where(block: true): it => block(
  width: 100%, fill: luma(247), stroke: 0.5pt + luma(190), inset: 9pt, radius: 3pt,
  breakable: false, text(size: 8.8pt, it),
)

#show table: it => block(breakable: false, it)

#let note(title, body) = block(
  width: 100%, fill: luma(232), inset: 10pt, radius: 3pt, breakable: false,
  [*#title.* #body],
)

// ---------- Vẽ cây ----------
#let hi = rgb("#ffc457")
#let N(label, ..kids, h: false, c: none) = (label: label, kids: kids.pos(), h: h, c: c)
#let E = none
#let NH = 20pt
#let LV = 42pt
#let GAP = 9pt
#let nw(t) = calc.max(22pt, t.label.clusters().len() * 5.3pt + 12pt)
#let sw(t) = {
  if t == none { return 22pt }
  if t.kids.len() == 0 { return nw(t) }
  calc.max(nw(t), t.kids.map(sw).sum() + GAP * (t.kids.len() - 1))
}
#let depth(t) = {
  if t == none or t.kids.len() == 0 { return 1 }
  1 + calc.max(..t.kids.map(depth))
}
#let draw(t, x, y) = {
  if t == none { return }
  let w = sw(t)
  let cx = x + w / 2
  if t.kids.len() > 0 {
    let total = t.kids.map(sw).sum() + GAP * (t.kids.len() - 1)
    let kx = x + (w - total) / 2
    for k in t.kids {
      if k != none {
        place(top + left, line(start: (cx, y + NH), end: (kx + sw(k) / 2, y + LV), stroke: 0.6pt))
        draw(k, kx, y + LV)
      }
      kx += sw(k) + GAP
    }
  }
  place(top + left, dx: cx - nw(t) / 2, dy: y, box(
    width: nw(t), height: NH, radius: 4pt, stroke: 0.7pt,
    fill: if t.c == "r" { rgb("#f4978e") } else if t.c == "b" { black } else if t.h { hi } else { white },
    align(center + horizon, text(size: 9pt, fill: if t.c == "b" { white } else { black }, t.label)),
  ))
}
#let tree(t, caption) = figure(
  box(width: sw(t), height: (depth(t) - 1) * LV + NH, draw(t, 0pt, 0pt)),
  caption: caption, supplement: [Hình], kind: image,
)

#let flow(title, ..steps) = block(width: 100%)[
  *Flow: #title*
  #enum(..steps.pos())
]
#let pair(a, b, caption) = figure(
  grid(columns: 2, column-gutter: 28pt, row-gutter: 8pt, align: center + top,
    box(width: sw(a), height: (depth(a) - 1) * LV + NH, draw(a, 0pt, 0pt)),
    box(width: sw(b), height: (depth(b) - 1) * LV + NH, draw(b, 0pt, 0pt)),
    [_Trước_], [_Sau_]),
  caption: caption, supplement: [Hình], kind: image,
)
// ---------- Trang bìa ----------
#align(center)[
  #v(3cm)
  #text(size: 30pt, weight: "bold")[String Algorithms]
  #v(0.4cm)
  #text(size: 13pt)[Lý thuyết, matching, prefix structures, hashing, suffix indexing và Python-like pseudocode.]
  #v(1.2cm)
]
#outline(title: [Mục lục], depth: 2, indent: auto)

= Foundations

== String và mô hình dữ liệu

*String* là một sequence các symbol. Trước khi chọn thuật toán, cần xác định symbol là gì. Với dữ liệu ASCII, một ký tự thường tương ứng một byte. Với Unicode, một code point có thể chiếm nhiều byte trong UTF-8. Grapheme cluster có thể gồm nhiều code point.

Trong Competitive Programming, statement thường định nghĩa alphabet rõ ràng, ví dụ chữ cái `a` đến `z`. Trong system programming, cần phân biệt byte offset, character index và grapheme index.

#table(
  columns: (auto, 1fr),
  [Term], [Ý nghĩa],
  [Alphabet], [Tập symbol có thể xuất hiện],
  [Pattern], [String cần tìm trong text],
  [Prefix], [Đoạn liên tiếp bắt đầu từ index 0],
  [Suffix], [Đoạn liên tiếp kết thúc ở cuối string],
  [Substring], [Đoạn liên tiếp `S[l:r]`],
  [Subsequence], [Dãy giữ nguyên thứ tự nhưng có thể bỏ qua vị trí],
  [Border], [Proper prefix đồng thời là suffix],
  [Period], [Độ dài `p` sao cho `S[i] = S[i-p]` khi index hợp lệ],
  [Rotation], [String nhận được bằng cách cắt tại một vị trí rồi nối hai phần đảo vị trí],
)

#table(columns: (auto, 1fr, 1fr, 1fr, 1fr, 1fr, 1fr), align: center,
  [Index], [0], [1], [2], [3], [4], [5],
  [Ký tự], [a], [b], [a], [b], [a], [c],
  [`S[0:i+1]`], [a], [ab], [aba], [abab], [ababa], [ababac],
)

== Substring khác Subsequence

Substring phải liên tiếp. Subsequence chỉ cần giữ thứ tự index.

Với `S = "abcdef"`:

- `"bcd"` là substring.
- `"bdf"` là subsequence nhưng không phải substring.
- `"db"` không phải subsequence vì đảo thứ tự.
- Prefix `"abc"` và suffix `"def"` đều là substring đặc biệt.

Khác biệt này quyết định cấu trúc thuật toán. Suffix Array và Rolling Hash thường thao tác trên substring. LCS thường thao tác trên subsequence.

== Index convention

Tài liệu này dùng interval nửa mở `[l,r)`. Độ dài substring là `r-l`. Substring rỗng khi `l=r`. Convention này giúp nối hai đoạn `[l,m)` và `[m,r)` mà không bị trùng index.

#note("Unicode và byte offset")[Python `str` index theo Unicode code point. Rust `String` lưu UTF-8 và chỉ cho phép slicing tại byte boundary hợp lệ. Nếu thuật toán cần tốc độ hoặc làm việc trực tiếp với protocol, hãy xác định rõ dùng bytes hay code points.]

== Các nhóm bài toán

- *Exact matching*: tìm một pattern trong text.
- *Multi-pattern matching*: tìm nhiều pattern trong cùng một lần scan.
- *Prefix query*: kiểm tra hoặc liệt kê string có prefix.
- *Substring equality*: so sánh hai substring.
- *Suffix ordering*: sắp xếp suffix theo lexicographic order.
- *Palindrome*: tìm substring đọc xuôi và ngược giống nhau.
- *Repeated substring*: tìm đoạn xuất hiện nhiều lần.
- *String automaton*: xử lý language hoặc tập pattern bằng state machine.

= Naive Matching

== Ý tưởng

Với text `T` có độ dài `n` và pattern `P` có độ dài `m`, thử từng vị trí bắt đầu từ `0` đến `n-m`. Tại mỗi vị trí, so sánh lần lượt các ký tự.

Worst-case time là $O(n m)$. Ví dụ text toàn ký tự `a` và pattern gồm nhiều ký tự `a` rồi kết thúc bằng `b`. Mỗi vị trí có thể so sánh gần hết pattern trước khi mismatch.

Ví dụ `T = "aaaaaa"`, `P = "aaab"`:

#table(columns: (auto,) + (1fr,) * 6, align: center,
  [Text], [a], [a], [a], [a], [a], [a],
  [Shift 0], [✓], [✓], [✓], [×], [], [],
  [Shift 1], [], [✓], [✓], [✓], [×], [],
  [Shift 2], [], [], [✓], [✓], [✓], [×],
)

```python
def naive_search(text, pattern):
    n, m = len(text), len(pattern)
    return [i for i in range(n - m + 1) if text[i:i + m] == pattern]
```

== Khi nào naive đủ tốt

- Pattern ngắn và text nhỏ.
- Số query rất ít.
- Alphabet và phân bố dữ liệu khiến mismatch xảy ra sớm.
- Cần baseline đơn giản để kiểm tra thuật toán tối ưu.

#note("Dùng naive làm oracle")[Với input nhỏ, naive matching rất hữu ích để test KMP, Z-function và Rolling Hash. Sinh nhiều string ngẫu nhiên ngắn, so sánh kết quả giữa implementation tối ưu và naive.]

= Prefix Function và KMP

== Border

Một string `B` là border của `S` nếu `B` vừa là prefix vừa là suffix của `S`. Border phải là proper prefix, nghĩa là ngắn hơn toàn bộ string.

Với `S = "ababab"`, các border là `"ab"` và `"abab"`. Border dài nhất có độ dài 4.

#table(columns: (auto, auto, auto, auto), align: left,
  [Độ dài], [Prefix], [Suffix], [Border],
  [2], [`ab`], [`ab`], [Có.],
  [3], [`aba`], [`bab`], [Không.],
  [4], [`abab`], [`abab`], [Có, dài nhất.],
  [5], [`ababa`], [`babab`], [Không.],
)

== Prefix function

`pi[i]` là độ dài border dài nhất của prefix `S[0:i+1]`.

Ví dụ `S = "ababa"`:

#table(
  columns: (auto, auto, auto, auto, auto, auto),
  align: center,
  [Index], [0], [1], [2], [3], [4],
  [S[i]], [a], [b], [a], [b], [a],
  [pi[i]], [0], [0], [1], [2], [3],
)

Tại index 4, prefix `"ababa"` có suffix `"aba"` trùng prefix `"aba"`, nên `pi[4]=3`.

=== Xây prefix function

Khi đang tính `pi[i]`, đặt `j = pi[i-1]`. Ta đang thử mở rộng border dài `j`.

- Nếu `S[i] == S[j]`, border được mở rộng thêm một ký tự.
- Nếu mismatch và `j > 0`, chuyển sang border ngắn hơn bằng `j = pi[j-1]`.
- Nếu mismatch tại `j=0`, kết quả là 0.

```python
def prefix_function(s):
    pi = [0] * len(s)
    for i in range(1, len(s)):
        j = pi[i - 1]
        while j > 0 and s[i] != s[j]:
            j = pi[j - 1]
        if s[i] == s[j]:
            j += 1
        pi[i] = j
    return pi
```

*Ví dụ failure chain.* Khi mismatch với $j = 4$, thử lần lượt $j = pi[3]$, sau đó $j = pi[j - 1]$, cho đến khi khớp hoặc $j = 0$. Text index không bao giờ lùi.

== Vì sao prefix function là O(n)

Biến `j` tăng nhiều nhất một đơn vị khi xử lý một ký tự mới. Mỗi lần mismatch, `j` giảm ít nhất một đơn vị theo failure chain. Tổng số lần tăng của `j` là O(n), do đó tổng số lần giảm cũng O(n). Vòng `while` lồng trong vòng `for` vẫn có tổng complexity tuyến tính.

== KMP Search

KMP dùng prefix function của pattern để scan text. `j` là số ký tự đầu pattern đang khớp với suffix của phần text đã đọc.

Khi mismatch, KMP không tăng index text quay lại. Nó chỉ lùi `j` theo failure chain. Khi `j` đạt độ dài pattern, ta ghi nhận match rồi lùi về border của toàn pattern để giữ overlapping match.

```python
def kmp_search(text, pattern):
    if not pattern:
        return list(range(len(text) + 1))

    pi = prefix_function(pattern)
    j = 0
    matches = []

    for i, ch in enumerate(text):
        while j > 0 and ch != pattern[j]:
            j = pi[j - 1]
        if ch == pattern[j]:
            j += 1
        if j == len(pattern):
            matches.append(i - len(pattern) + 1)
            j = pi[j - 1]

    return matches
```

Prefix function của pattern `abab`:

#table(columns: (auto, auto, auto, auto, auto), align: center,
  [`i`], [0], [1], [2], [3],
  [`P[i]`], [a], [b], [a], [b],
  [`pi[i]`], [0], [0], [1], [2],
)

=== Trace KMP

Với pattern `abab` và text `ababcabab`:

#table(columns: (auto,) + (1fr,) * 9, align: center,
  [Text index], [0], [1], [2], [3], [4], [5], [6], [7], [8],
  [Ký tự], [a], [b], [a], [b], [c], [a], [b], [a], [b],
  [`j` sau bước], [1], [2], [3], [2], [0], [1], [2], [3], [2],
  [Match tại], [], [], [], [0], [], [], [], [], [5],
)

Cột `j` ghi giá trị sau khi đã lùi về $pi[3] = 2$ ở mỗi lần match.

Sau khi match tại index 0, KMP giữ border `"ab"` thay vì reset state về 0. Vì vậy pattern vẫn có thể bắt đầu match tại một vị trí overlap.

== Ứng dụng prefix function

- Tìm tất cả border của một string.
- Tìm period ngắn nhất.
- Tìm prefix xuất hiện ở giữa string.
- Đếm số lần mỗi prefix xuất hiện.
- Tìm pattern trong text bằng KMP.
- Giải các bài toán periodicity.

Một string độ dài `n` có period nhỏ nhất `p = n - pi[n-1]` nếu `n` chia hết cho `p`. Nếu không chia hết, công thức này cho candidate period nhưng chưa đảm bảo string là lặp nguyên số lần.

= Z-function

== Định nghĩa

`z[i]` là độ dài longest substring bắt đầu tại index `i` khớp với prefix của string. Thường đặt `z[0]=0` theo convention trong tài liệu này.

Với `S = "abacaba"`:

#table(
  columns: (auto, auto, auto, auto, auto, auto, auto, auto),
  align: center,
  [Index], [0], [1], [2], [3], [4], [5], [6],
  [S[i]], [a], [b], [a], [c], [a], [b], [a],
  [z[i]], [0], [0], [1], [0], [3], [0], [1],
)

== Linear Z algorithm

Duy trì đoạn `[l,r]` là rightmost segment đã biết khớp với prefix của string.

Nếu `i <= r`, ta có thể copy một phần thông tin từ vị trí đối xứng `i-l`. Phần copy bị giới hạn bởi `r-i+1`. Sau đó expand trực tiếp cho đến khi mismatch.

```python
def z_function(s):
    n = len(s)
    z = [0] * n
    l = r = 0

    for i in range(1, n):
        if i <= r:
            z[i] = min(r - i + 1, z[i - l])

        while i + z[i] < n and s[z[i]] == s[i + z[i]]:
            z[i] += 1

        if i + z[i] - 1 > r:
            l, r = i, i + z[i] - 1

    return z
```

Trace Z-box với `S = "abacaba"`:

#table(columns: (auto, auto, auto, auto), align: center,
  [`i`], [Copy ban đầu], [`z[i]` sau expand], [`[l, r]`],
  [1], [0], [0], [[0, 0]],
  [2], [0], [1], [[2, 2]],
  [3], [0], [0], [[2, 2]],
  [4], [0], [3], [[4, 6]],
  [5], [0], [0], [[4, 6]],
  [6], [1], [1], [[4, 6]],
)

== Pattern matching bằng Z

Ghép `P + separator + T`, rồi tính Z-function. Separator phải không xuất hiện trong alphabet. Match tại một vị trí text khi giá trị Z bằng độ dài pattern.

Time là $O(n+m)$. Cách làm này ngắn gọn và thường hữu ích trong Competitive Programming.

== Prefix function và Z-function

#table(columns: (auto, 1fr, 1fr), align: left,
  [Tiêu chí], [Prefix function], [Z-function],
  [Ý nghĩa], [Border của prefix kết thúc tại `i`.], [Đoạn từ `i` khớp prefix toàn string.],
  [Cơ chế], [Failure link.], [Rightmost Z-box.],
  [Matching], [KMP.], [Concatenation + Z.],
  [Ứng dụng nổi bật], [Border, period.], [Prefix match tại mọi vị trí.],
)

= Trie và Radix Tree

== Trie

Trie lưu tập string theo prefix. Mỗi edge đại diện một symbol. Tất cả string có chung prefix sẽ đi qua chung path.

#tree(
  N("root",
    N("c", N("a", N("r", h: true), N("t", h: true))),
    N("d", N("o", N("g", h: true)))),
  [Trie lưu các word `car`, `cat` và `dog`. Node có terminal marker là điểm kết thúc một word.],
)

Trie node cần lưu:

- `children`: mapping từ symbol sang child.
- `terminal`: có word kết thúc tại node hay không.
- Optional metadata: số word đi qua node, frequency, payload hoặc parent.

=== Insert

```python
class TrieNode:
    def __init__(self):
        self.children = {}
        self.terminal = False

def insert(root, word):
    node = root
    for ch in word:
        if ch not in node.children:
            node.children[ch] = TrieNode()
        node = node.children[ch]
    node.terminal = True
```

=== Search và prefix query

Search đi theo từng ký tự. Nếu thiếu edge, word không tồn tại. Khi tới node cuối, cần kiểm tra `terminal`. Prefix query chỉ cần kiểm tra path tồn tại, không cần terminal.

```python
def walk(root, s):
    node = root
    for ch in s:
        if ch not in node.children:
            return None
        node = node.children[ch]
    return node

def search(root, word):
    node = walk(root, word)
    return node is not None and node.terminal

def starts_with(root, prefix):
    return walk(root, prefix) is not None
```

Time $O(L)$ mỗi query với `L` là độ dài string. Memory tối đa tỷ lệ tổng số ký tự được insert nếu mọi prefix đều khác nhau.

== Radix Tree

Radix Tree nén các chain chỉ có một child thành edge mang label nhiều ký tự. Nó giảm số node và pointer khi tập string có nhiều prefix chung.

#figure(
  grid(columns: 2, column-gutter: 40pt, row-gutter: 8pt, align: center + top,
    box(width: 30pt, height: 4 * LV + NH, draw(N("root", N("t", N("e", N("s", N("t", h: true))))), 0pt, 0pt)),
    box(width: 36pt, height: LV + NH, draw(N("root", N("test", h: true)), 0pt, 0pt)),
    [_Trie_], [_Radix Tree_]),
  caption: [Cùng lưu word `test`: Radix Tree nén chain một child.], supplement: [Hình], kind: image,
)

Khi insert một word, tìm edge có prefix chung. Nếu word khớp một phần edge, cần split edge tại longest common prefix. Node trung gian mới có thể là terminal nếu word kết thúc tại đó.

== Binary Trie

Binary Trie chỉ dùng alphabet `{0,1}`. Nó thường được dùng cho XOR query trên integer.

Để maximize `x XOR y`, tại mỗi bit ta ưu tiên đi sang child có bit ngược với bit của `x`. Nếu nhánh đó không tồn tại thì đi nhánh cùng bit.

#table(columns: (auto, auto, auto), align: center,
  [Bit của `x`], [Ưu tiên bit của `y`], [Bit của `x XOR y`],
  [0], [1], [1],
  [1], [0], [1],
)

```python
def max_xor(nums, bits=31):            # Số không âm nhỏ hơn 2**bits.
    root, best = {}, 0
    for x in nums:
        node = root
        for b in range(bits - 1, -1, -1):
            node = node.setdefault(x >> b & 1, {})
        node, y = root, 0
        for b in range(bits - 1, -1, -1):
            bit = x >> b & 1
            take = 1 - bit if 1 - bit in node else bit
            y = y << 1 | (take ^ bit)
            node = node[take]
        best = max(best, y)
    return best
```

= Aho-Corasick

== Bài toán multi-pattern matching

KMP giải tốt bài toán một pattern. Nếu có hàng nghìn pattern và một text lớn, chạy KMP riêng cho từng pattern có thể tốn $O(k n)$.

Aho-Corasick kết hợp Trie và failure links để scan text một lần và tìm nhiều pattern.

== Failure link

Failure link của node `v` trỏ đến node biểu diễn suffix dài nhất của string tại `v` mà cũng là prefix của một pattern.

#tree(
  N("root",
    N("a", N("b", N("a", h: true))),
    N("b", N("a", N("b", h: true)))),
  [Trie của các pattern minh họa. Failure link nối node về suffix-prefix tương thích.],
)

Failure link tương tự prefix function của KMP nhưng mở rộng từ một pattern sang nhiều pattern có chung prefix.

== Build và scan

#flow([Aho-Corasick],
  [Insert tất cả pattern vào Trie.],
  [Đặt failure link của root child về root.],
  [BFS theo depth để tính failure link cho các node còn lại.],
  [Có thể gom output của suffix failure state vào node hiện tại.],
  [Scan text, đi theo transition hoặc failure link khi không có edge trực tiếp.],
  [Mỗi lần tới node có output, ghi nhận pattern kết thúc tại vị trí hiện tại.],
)

Khi alphabet nhỏ cố định, transition có thể được materialize thành bảng. Khi alphabet lớn, dùng mapping sparse để tiết kiệm memory.

```python
from collections import deque

def build_automaton(patterns):
    goto, fail, out = [{}], [0], [[]]
    for idx, word in enumerate(patterns):   # Các pattern khác rỗng.
        u = 0
        for ch in word:
            if ch not in goto[u]:
                goto[u][ch] = len(goto)
                goto.append({})
                fail.append(0)
                out.append([])
            u = goto[u][ch]
        out[u].append(idx)
    queue = deque(goto[0].values())
    while queue:
        u = queue.popleft()
        for ch, v in goto[u].items():
            f = fail[u]
            while f and ch not in goto[f]:
                f = fail[f]
            fail[v] = goto[f].get(ch, 0)
            out[v] = out[v] + out[fail[v]]
            queue.append(v)
    return goto, fail, out

def ac_search(text, patterns):              # Trả về (start, index pattern).
    goto, fail, out = build_automaton(patterns)
    u, result = 0, []
    for i, ch in enumerate(text):
        while u and ch not in goto[u]:
            u = fail[u]
        u = goto[u].get(ch, 0)
        result += [(i - len(patterns[k]) + 1, k) for k in out[u]]
    return result
```

*Ví dụ.* Với pattern `aba` và `bab`, failure link của các node là:

#table(columns: (auto, auto, auto, auto, auto, auto, auto), align: center,
  [Node], [`a`], [`ab`], [`aba`], [`b`], [`ba`], [`bab`],
  [Failure link], [root], [`b`], [`ba`], [root], [`a`], [`ab`],
)

=== Complexity

Gọi `M` là tổng độ dài của mọi pattern, `n` là độ dài text và `z` là tổng số match.

- Trie build cần $O(M)$ node insertion.
- Failure link build phụ thuộc cách lưu transition. Với alphabet cố định và transition được hoàn thiện có thể đạt $O(M   |Sigma|)$ theo cách xây bảng trực tiếp.
- Scan có thể đạt $O(n+z)$ với transition đã chuẩn bị.

Ứng dụng gồm spam filter, keyword scanner, intrusion detection, DNA motif matching và bộ lọc nhiều phrase.

= Rolling Hash

== Polynomial rolling hash

Một string có thể được ánh xạ thành integer modulo `M` bằng polynomial hash. Với base `B`, một cách định nghĩa là:

$ H(S) = sum_(i=0)^(n-1) "code"(S[i]) B^(n-1-i) mod M $

Prefix hash cho phép tính hash của substring bằng phép trừ hai prefix hash đã chuẩn hóa.

Giả sử `pref[i]` là hash của prefix `S[0:i]`. Khi đó:

$ "hash"(l,r) = "pref"[r] - "pref"[l] B^(r-l) mod M $

$ underbrace("pref"[r], S[0:r]) - underbrace("pref"[l] dot B^(r-l), S[0:l] "dịch trái") = underbrace("hash"(l, r), S[l:r]) space (mod M) $

```python
def build_hash(s, base, mod):
    pref = [0] * (len(s) + 1)
    power = [1] * (len(s) + 1)

    for i, ch in enumerate(s):
        pref[i + 1] = (pref[i] * base + ord(ch)) % mod
        power[i + 1] = power[i] * base % mod

    return pref, power

def substring_hash(pref, power, left, right, mod):
    length = right - left
    return (pref[right] - pref[left] * power[length]) % mod
```

== Collision

Hash là ánh xạ nhiều string sang hữu hạn residue. Vì vậy hai string khác nhau có thể có cùng hash. Đây gọi là collision.

Double hashing dùng hai modulus để giảm xác suất collision. Tuy nhiên, nếu correctness phải tuyệt đối, hash match vẫn cần verification hoặc một cấu trúc deterministic khác.

#note("Randomized base")[Trong một số bài, base được chọn ngẫu nhiên trong miền hợp lệ để tránh input adversarial cố định. Chọn modulus và base cần đảm bảo phép toán không overflow trước khi modulo.]

== Rabin-Karp

Rabin-Karp so sánh hash của pattern với hash từng substring có cùng độ dài trong text. Khi hash bằng nhau, có thể verify ký tự để loại false positive.

- Build hash pattern: $O(m)$.
- Scan mọi substring: $O(n)$.
- Verify collision: tùy dữ liệu, worst-case có thể tăng lên $O(n m)$.

```python
def rabin_karp(text, pattern, base=911382323, mod=10**9 + 7):
    n, m = len(text), len(pattern)
    if m == 0 or m > n:
        return []
    pref, power = build_hash(text, base, mod)
    target = build_hash(pattern, base, mod)[0][m]
    return [i for i in range(n - m + 1)
            if substring_hash(pref, power, i, i + m, mod) == target
            and text[i:i + m] == pattern]          # verify collision
```

== Ứng dụng

- Substring equality query.
- Tìm duplicate substring.
- Longest common prefix bằng binary search theo độ dài.
- Rabin-Karp pattern matching.
- So sánh path label hoặc sequence trong một số bài toán.

= Suffix Array và LCP

== Suffix

Suffix tại vị trí `i` là string `S[i:n]`. Suffix Array lưu các starting index theo thứ tự lexicographic, thay vì copy toàn bộ suffix.

Với `S = "banana"`:

#table(columns: (auto, auto, auto, auto), align: (center, center, left, center),
  [Rank], [`SA[rank]`], [Suffix], [`LCP[rank]`],
  [0], [5], [`a`], [0],
  [1], [3], [`ana`], [1],
  [2], [1], [`anana`], [3],
  [3], [0], [`banana`], [0],
  [4], [4], [`na`], [0],
  [5], [2], [`nana`], [2],
)

Vì suffixes có thể chia sẻ phần lớn ký tự, lưu index tiết kiệm memory hơn lưu toàn bộ string.

== Doubling construction

Ban đầu mỗi suffix được xếp hạng theo ký tự đầu tiên. Sau đó ở vòng `k`, so sánh cặp rank:

`(rank[i], rank[i + 2^k])`

Mỗi vòng phân biệt prefix dài gấp đôi vòng trước. Khi mọi rank khác nhau, thứ tự suffix đã được xác định.

#table(columns: (auto, auto, 1fr), align: left,
  [Vòng], [Độ dài so sánh], [Key của suffix `i`],
  [Khởi tạo], [1], [`S[i]`],
  [$k = 0$], [2], [`(rank[i], rank[i+1])`],
  [$k = 1$], [4], [`(rank[i], rank[i+2])`],
  [$k = 2$], [8], [`(rank[i], rank[i+4])`],
)

```python
def suffix_array(s):
    n = len(s)
    sa, rank, k = list(range(n)), [ord(c) for c in s], 1
    while n > 1:
        key = lambda i: (rank[i], rank[i + k] if i + k < n else -1)
        sa.sort(key=key)
        new = [0] * n
        for a, b in zip(sa, sa[1:]):
            new[b] = new[a] + (key(a) != key(b))
        rank = new
        if rank[sa[-1]] == n - 1:
            break
        k *= 2
    return sa
```

Một implementation sort comparison thông thường thường có complexity $O(n log^2 n)$. Các biến thể dùng counting sort hoặc radix sort đạt $O(n log n)$ trong điều kiện phù hợp.

== LCP Array

`LCP[i]` là longest common prefix của suffix `SA[i]` và suffix đứng trước nó trong suffix array. Kasai algorithm xây LCP trong $O(n)$.

Ý tưởng của Kasai: nếu LCP của suffix bắt đầu tại `i` với suffix đứng trước nó là `h`, khi dịch hai suffix sang phải một vị trí, LCP mới ít nhất `h-1`. Vì vậy có thể bắt đầu so sánh từ `h-1`, không cần bắt đầu lại từ 0.

```python
def lcp_array(s, sa):                  # Kasai.
    n = len(s)
    rank = [0] * n
    for r, i in enumerate(sa):
        rank[i] = r
    lcp, h = [0] * n, 0
    for i in range(n):
        if rank[i] == 0:
            h = 0
            continue
        j = sa[rank[i] - 1]
        while i + h < n and j + h < n and s[i + h] == s[j + h]:
            h += 1
        lcp[rank[i]] = h
        h = max(h - 1, 0)
    return lcp
```

Kết quả với `banana` là cột `LCP` trong bảng ở mục Suffix.

== Distinct substrings

String có độ dài `n` có tổng cộng `n(n+1)/2` substring không rỗng nếu phân biệt theo vị trí. Khi duyệt suffix theo thứ tự lexicographic, suffix `SA[i]` đóng góp các prefix dài hơn `LCP[i]`.

Vì vậy:

$ "distinct" = n(n+1)/2 - sum_(i=0)^(n-1) "LCP"[i] $

Suffix Array và LCP cũng hỗ trợ longest repeated substring, tìm pattern bằng binary search và nhiều bài toán lexicographic.

= Manacher và Palindrome

== Palindrome center

Palindrome có center ở giữa một ký tự với palindrome lẻ, hoặc giữa hai ký tự với palindrome chẵn. Expand-around-center kiểm tra từng center nhưng worst-case là $O(n^2)$.

Manacher giữ rightmost palindrome đã xác định. Khi center mới nằm trong palindrome này, ta dùng symmetry để khởi tạo radius rồi expand phần chưa biết.

Với `S = "ababac"`:

#table(columns: (auto,) + (1fr,) * 6, align: center,
  [`i`], [0], [1], [2], [3], [4], [5],
  [`S[i]`], [a], [b], [a], [b], [a], [c],
  [`d1[i]`], [1], [2], [3], [2], [1], [1],
  [`d2[i]`], [0], [0], [0], [0], [0], [0],
)

== Odd và even radius

Có thể tính riêng:

- `d1[i]`: radius của palindrome lẻ có center tại `i`, bao gồm ký tự center.
- `d2[i]`: radius của palindrome chẵn có center giữa `i-1` và `i`.

Hoặc chèn separator vào giữa các ký tự để biến mọi palindrome thành dạng center thống nhất. Cách riêng odd/even thường dễ giải thích và tránh nhầm index.

```python
def manacher(s):
    n = len(s)
    d1, d2 = [0] * n, [0] * n
    l, r = 0, -1
    for i in range(n):                 # Palindrome lẻ.
        k = 1 if i > r else min(d1[l + r - i], r - i + 1)
        while i - k >= 0 and i + k < n and s[i - k] == s[i + k]:
            k += 1
        d1[i] = k
        if i + k - 1 > r:
            l, r = i - k + 1, i + k - 1
    l, r = 0, -1
    for i in range(n):                 # Palindrome chẵn.
        k = 0 if i > r else min(d2[l + r - i + 1], r - i + 1)
        while i - k - 1 >= 0 and i + k < n and s[i - k - 1] == s[i + k]:
            k += 1
        d2[i] = k
        if i + k - 1 > r:
            l, r = i - k, i + k - 1
    return d1, d2
```

== Complexity

Manacher chạy $O(n)$ vì right boundary chỉ tăng. Mỗi ký tự nằm trong vùng đã xác nhận được tái sử dụng bằng symmetry. Mỗi lần expand vượt right boundary, boundary tăng thêm và không thể giảm.

Ứng dụng:
- Longest palindromic substring.
- Đếm palindrome theo center.
- Tìm palindrome radius tại mọi vị trí.
- Hỗ trợ các bài toán đối xứng trong string.

= Suffix Automaton

== Ý tưởng

Suffix Automaton (SAM) là một finite-state representation của tất cả substring của string gốc. Mỗi state đại diện một lớp end-position tương đương. Một state lưu `len`, `link` và transition theo ký tự.

SAM có tối đa `2n-1` state với string độ dài `n` nếu `n > 1`. Nó hỗ trợ nhiều bài toán substring trong thời gian tuyến tính sau khi build.

#table(columns: (auto, 1fr), align: left,
  [Trường], [Ý nghĩa],
  [`len`], [Độ dài substring dài nhất của state.],
  [`link`], [Suffix link tới state chứa suffix dài nhất thuộc lớp khác.],
  [`next`], [Transition theo ký tự.],
)

```python
def build_sam(s):
    nxt, link, length, last = [{}], [-1], [0], 0
    for c in s:
        cur = len(nxt)
        nxt.append({})
        link.append(0)
        length.append(length[last] + 1)
        p = last
        while p != -1 and c not in nxt[p]:
            nxt[p][c] = cur
            p = link[p]
        if p != -1:
            q = nxt[p][c]
            if length[p] + 1 == length[q]:
                link[cur] = q
            else:                      # Tách state q bằng clone.
                clone = len(nxt)
                nxt.append(dict(nxt[q]))
                link.append(link[q])
                length.append(length[p] + 1)
                while p != -1 and nxt[p].get(c) == q:
                    nxt[p][c] = clone
                    p = link[p]
                link[q] = link[cur] = clone
        last = cur
    return nxt, link, length
```

Số distinct substring không rỗng bằng tổng `length[v] - length[link[v]]` trên mọi state khác initial state.

== Applications

- Kiểm tra một pattern có phải substring hay không bằng cách đi transition từ initial state.
- Đếm distinct substrings.
- Tìm longest common substring của hai string.
- Đếm occurrence dựa trên end-position count sau khi propagate theo suffix link.

SAM là chủ đề nâng cao. Nên học sau khi hiểu suffix array, LCP và automaton cơ bản.

= Lựa chọn cấu trúc và Complexity

#table(
  columns: (1.35fr, 1.3fr, 1.2fr),
  [Bài toán], [Công cụ], [Complexity tiêu biểu],
  [Một pattern trong text], [KMP hoặc Z], [$O(n+m)$],
  [Nhiều pattern], [Aho-Corasick], [$O(M+n+z)$],
  [Prefix dictionary], [Trie], [$O(L)$ mỗi query],
  [Substring equality], [Rolling Hash], [$O(1)$ query sau build],
  [Suffix ordering], [Suffix Array], [$O(n log^2 n)$ cơ bản],
  [LCP kề nhau], [Kasai], [$O(n)$ sau SA],
  [Longest palindrome], [Manacher], [$O(n)$],
  [All substrings membership], [Suffix Automaton], [$O(n)$ build],
)

= Correctness và Implementation Notes

== Invariant quan trọng

- KMP: `j` là độ dài prefix pattern khớp với suffix của phần text đã đọc.
- Z-function: `[l,r]` là rightmost segment khớp với prefix.
- Trie: node đại diện đúng prefix trên path từ root.
- Aho-Corasick: failure link trỏ suffix dài nhất còn là prefix trong Trie.
- Rolling Hash: prefix hash lưu đúng polynomial hash theo convention đã chọn.
- Suffix Array: rank phản ánh thứ tự lexicographic của prefix có độ dài đang xét.
- Manacher: radius đã tính đúng và rightmost palindrome không bị bỏ sót.

== Edge cases

- Empty text và empty pattern.
- Pattern dài hơn text.
- Overlapping matches.
- Repeated characters như `aaaaaa`.
- Alphabet lớn hoặc Unicode.
- Chỉ một ký tự.
- String palindrome toàn bộ.
- Hash collision.
- Inclusive interval bị nhầm với half-open interval.
- Trie có một word là prefix của word khác.
- Nhiều pattern có suffix chung.

== Quy trình chọn thuật toán

#flow([Chọn string algorithm],
  [Chỉ một pattern: bắt đầu với KMP hoặc Z-function.],
  [Nhiều pattern: xem xét Aho-Corasick.],
  [Prefix lookup hoặc autocomplete: Trie hoặc Radix Tree.],
  [Substring equality: Rolling Hash nếu chấp nhận xác suất collision.],
  [Sort suffix và repeated substring: Suffix Array + LCP.],
  [Palindrome tại nhiều center: Manacher.],
  [Tập hợp mọi substring: cân nhắc Suffix Automaton.],
)
