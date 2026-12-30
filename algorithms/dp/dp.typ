#set document(title: "Dynamic Programming")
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
  #text(size: 30pt, weight: "bold")[Dynamic Programming]
  #v(0.4cm)
  #text(size: 13pt)[Lý thuyết, state design, recurrence, operation flow, proof và Python-like pseudocode.]
  #v(1.2cm)
]
#outline(title: [Mục lục], depth: 2, indent: auto)

= Foundations

== Dynamic Programming là gì

*Dynamic Programming (DP)* là một cách thiết kế thuật toán trong đó bài toán được biểu diễn thành các *state* nhỏ hơn. Mỗi state được giải một lần, kết quả được lưu lại và tái sử dụng khi state đó xuất hiện trong nhiều nhánh tính toán.

DP không phải một kiểu recursion. Recursion chỉ là cách viết lời gọi hàm. DP là cách mô hình hóa bài toán sao cho các subproblem có quan hệ rõ ràng và có thể dùng lại kết quả.

Hai dấu hiệu thường gặp là:

- *Overlapping subproblems*: cùng một subproblem xuất hiện nhiều lần trong cây recursion.
- *Optimal substructure*: lời giải tối ưu của bài toán lớn có thể được ghép từ lời giải tối ưu của các subproblem phù hợp.

#note("Không phải recursion nào cũng là DP")[Nếu mỗi nhánh recursion xử lý một phần độc lập và không có subproblem lặp lại, memoization có thể không giảm đáng kể thời gian. Ngược lại, việc có subproblem lặp lại cũng chưa đủ. Transition vẫn phải mô tả đúng bài toán.]

=== Overlapping subproblems nhìn qua Fibonacci

Với recurrence $F(n) = F(n-1) + F(n-2)$, cây recursion có nhiều lời gọi tính cùng một giá trị. Ví dụ $F(3)$ được yêu cầu từ cả nhánh $F(5) -> F(4) -> F(3)$ và nhánh $F(5) -> F(3)$.

#tree(
  N("F(5)",
    N("F(4)", N("F(3)", N("F(2)"), N("F(1)")), N("F(2)", N("F(1)"), N("F(0)"))),
    N("F(3)", N("F(2)", N("F(1)"), N("F(0)")), N("F(1)"))),
  [Cây recursion của Fibonacci. Các node cùng nhãn là cùng một subproblem bị tính nhiều lần.],
)

Nếu lưu kết quả của $F(3)$ sau lần đầu tiên, những lần gọi tiếp theo chỉ cần lookup. Cây recursion được thay bằng một dependency graph có các state dùng chung.

#table(columns: (auto, 1fr, 1fr), align: left,
  [Lời gọi], [Không có cache], [Có memoization],
  [$F(3)$ từ $F(4)$], [Tính cả subtree.], [Tính lần đầu rồi lưu.],
  [$F(3)$ từ $F(5)$], [Tính lại cả subtree.], [Lookup $O(1)$.],
  [Tổng chi phí của $F(n)$], [Tăng theo hàm mũ.], [$O(n)$ phép cộng.],
)

== Mô hình một bài toán DP

Một thiết kế DP nên có năm thành phần. Nếu thiếu một trong các thành phần này, recurrence thường trở nên mơ hồ hoặc implementation khó kiểm tra.

#table(
  columns: (auto, 1fr),
  align: (left, left),
  [Thành phần], [Câu hỏi cần trả lời],
  [State], [Một entry `dp[...]` đại diện cho bài toán con nào?],
  [Transition], [Từ những state trước nào có thể tính state hiện tại?],
  [Base case], [Những state nhỏ nhất có đáp án trực tiếp là gì?],
  [Evaluation order], [Tính state theo thứ tự nào để dependency đã sẵn sàng?],
  [Final answer], [Đáp án nằm ở một state, nhiều state hay phép tổng hợp nào?],
)

Ví dụ với bài toán đi từ góc trên trái đến góc dưới phải của grid, chỉ được di chuyển sang phải hoặc xuống dưới. Gọi $"dp"[i][j]$ là số đường đi đến ô $(i,j)$.

- *State*: `dp[i][j]` là số cách đến ô `(i, j)`.
- *Transition*: đường đi cuối cùng phải đến từ trên hoặc từ trái.
- *Base case*: ô đầu có đúng một cách đến.
- *Evaluation order*: duyệt theo row từ trên xuống và column từ trái sang phải.
- *Answer*: `dp[n-1][m-1]`.

Bảng `dp` cho grid $3 times 3$:

#table(columns: (auto, auto, auto, auto), align: center,
  [row \\ col], [0], [1], [2],
  [0], [1], [1], [1],
  [1], [1], [2], [3],
  [2], [1], [3], [6],
)

Mỗi ô không nằm trên biên bằng tổng ô phía trên và ô bên trái, nên đáp án là `dp[2][2] = 6`.

== State phải đủ thông tin

State phải giữ mọi thông tin ảnh hưởng đến phần quyết định còn lại. Giả sử một bài toán yêu cầu chọn project không overlap theo thời gian. Chỉ lưu số project đã chọn là không đủ. Ta cần biết project cuối cùng hoặc thời điểm kết thúc của lựa chọn trước đó.

State cũng không nên chứa thông tin thừa. Nếu một biến không ảnh hưởng đến transition hoặc đáp án của subproblem, đưa nó vào state sẽ làm số state phình to.

Một câu mô tả tốt thường có dạng:

- `dp[i]` là đáp án tốt nhất cho prefix kết thúc tại vị trí `i`.
- `dp[i][c]` là giá trị lớn nhất khi xét `i` item đầu với capacity `c`.
- `dp[mask][v]` là chi phí nhỏ nhất để đi qua tập đỉnh `mask` và kết thúc tại `v`.
- `dp[l][r]` là chi phí tối ưu để xử lý interval đóng `[l, r]`.
- `dp[u][state]` là đáp án của subtree gốc `u` khi node `u` ở một trạng thái nhất định.

#note("Kiểm tra state")[Hãy thử hai prefix hoặc hai subproblem có cùng state. Nếu phần còn lại của bài toán vẫn cần biết thêm thông tin để quyết định, state hiện tại chưa đủ.]

== Recurrence và dependency graph

Transition thường được viết thành một recurrence. Mỗi state là một node. Nếu state `v` cần state `u`, vẽ edge từ `u` sang `v`. Khi dependency graph là DAG, ta có thể tính theo topological order.

#table(columns: (auto, auto, 1fr), align: left,
  [State], [Phụ thuộc], [Thời điểm tính được],
  [`dp[0]`, `dp[1]`], [Không có.], [Base case, tính trước.],
  [`dp[2]`], [`dp[0]`, `dp[1]`], [Sau hai base case.],
  [`dp[3]`], [`dp[1]`, `dp[2]`], [Sau `dp[2]`.],
  [`dp[4]`], [`dp[2]`, `dp[3]`], [Sau `dp[3]`.],
)

Không phải mọi dependency graph đều được vẽ thành tree. Tree không có node được dùng chung. DP thường có graph dạng DAG vì nhiều state phía sau có thể cùng phụ thuộc một state phía trước.

== Memoization và Tabulation

*Memoization* là cách tiếp cận top-down. Bắt đầu từ state cần đáp án, gọi recursive tới các dependency. Chỉ những state thật sự được truy cập mới được tính.

*Tabulation* là cách tiếp cận bottom-up. Tạo bảng và đi theo một thứ tự đã biết để tất cả dependency của state hiện tại đã được tính.

#table(
  columns: (auto, 1fr, 1fr),
  [Tiêu chí], [Memoization], [Tabulation],
  [Hướng], [Từ state gốc đi xuống dependency], [Từ state nhỏ lên state lớn],
  [State được tính], [Thường chỉ state reachable], [Thường tính toàn bộ vùng bảng],
  [Overhead], [Call stack và cache lookup], [Vòng lặp và truy cập mảng],
  [Rủi ro], [Recursion depth lớn], [Sai thứ tự dependency],
  [Phù hợp], [State reachable thưa hoặc recurrence tự nhiên], [State dày và thứ tự tính rõ],
)

#table(columns: (1fr, 1fr), align: center,
  [Top-down], [Bottom-up],
  [Gọi `dp[n]`], [Gán `dp[0]`, `dp[1]`],
  [Gọi tiếp `dp[n-1]`, `dp[n-2]`], [Tính `dp[2]`, `dp[3]`, ...],
  [Dừng ở base case rồi trả ngược lên], [Dừng khi tới `dp[n]`],
)

=== Memoization

```python
def solve(state):
    if state in memo:
        return memo[state]

    if is_base_case(state):
        return base_value(state)

    answer = combine(
        solve(next_state)
        for next_state in dependencies(state)
    )
    memo[state] = answer
    return answer
```

Cache cần phân biệt rõ state chưa được tính và state đã tính nhưng có đáp án bằng `0`, `False` hoặc `None`. Một số implementation dùng sentinel riêng hoặc hai mảng `seen` và `value`.

=== Tabulation

```python
dp = initialize_all_states()

for state in states_in_dependency_order:
    dp[state] = transition(dp, state)

return extract_answer(dp)
```

Tabulation không tự động nhanh hơn memoization. Ưu điểm lớn là kiểm soát thứ tự, tránh call stack và thường có memory layout đơn giản hơn.

== Quy trình thiết kế

#flow([Thiết kế một DP mới],
  [Đọc constraint và ước lượng số state tối đa.],
  [Viết một câu định nghĩa cho mỗi state.],
  [Liệt kê lựa chọn cuối cùng hoặc trạng thái trước đó.],
  [Viết recurrence và base case.],
  [Vẽ dependency hoặc xác định evaluation order.],
  [Chứng minh recurrence xét đủ và chỉ xét lựa chọn hợp lệ.],
  [Tính số state nhân với số transition trên mỗi state.],
  [Tối ưu memory sau khi recurrence đúng.],
)

= Linear DP

== Prefix DP và recurrence một chiều

Linear DP thường có index biểu diễn prefix hoặc position. Tuy nhiên, `dp[i]` có thể mang nhiều ý nghĩa khác nhau. Ba cách định nghĩa phổ biến:

- Đáp án trên prefix `a[0:i+1]`.
- Đáp án của một lời giải bắt buộc kết thúc tại `i`.
- Đáp án của suffix bắt đầu tại `i`.

Không được dùng lẫn ba ý nghĩa này. Một transition đúng với prefix DP có thể sai với ending-at-i DP.

=== Fibonacci và Climbing Stairs

Với Fibonacci, `dp[i] = dp[i-1] + dp[i-2]`. Với climbing stairs, nếu có thể đi 1 hoặc 2 bậc, số cách đến bậc `i` cũng có recurrence tương tự.

#table(
  columns: (auto, auto, auto, auto, auto, auto),
  align: center,
  [i], [0], [1], [2], [3], [4],
  [F(i)], [0], [1], [1], [2], [3],
  [Ways(i)], [1], [1], [2], [3], [5],
)

Cần chú ý base case của hai bài khác nhau. Với Fibonacci, `F(0)=0`. Với climbing stairs, có một cách đứng ở bậc 0 mà chưa thực hiện bước nào, nên `ways(0)=1`.

```python
def fibonacci(n):
    if n <= 1:
        return n
    prev2, prev1 = 0, 1
    for i in range(2, n + 1):
        cur = prev1 + prev2
        prev2, prev1 = prev1, cur
    return prev1
```

Vì chỉ cần hai state trước, memory được nén từ $O(n)$ xuống $O(1)$. Time vẫn là $O(n)$.

=== Grid Paths

Với grid có obstacle, số đường đi đến ô `(i,j)` là tổng số đường đi từ trên và trái nếu ô hiện tại có thể đi vào.

```python
def grid_paths(blocked):
    n, m = len(blocked), len(blocked[0])
    dp = [[0] * m for _ in range(n)]

    if blocked[0][0]:
        return 0

    dp[0][0] = 1
    for i in range(n):
        for j in range(m):
            if blocked[i][j] or (i == 0 and j == 0):
                continue
            if i > 0:
                dp[i][j] += dp[i - 1][j]
            if j > 0:
                dp[i][j] += dp[i][j - 1]
    return dp[n - 1][m - 1]
```

Bảng đếm đường đi trong grid rỗng $4 times 4$:

#table(columns: (auto, auto, auto, auto), align: center, inset: 8pt,
  [1], [1], [1], [1],
  [1], [2], [3], [4],
  [1], [3], [6], [10],
  [1], [4], [10], [20],
)

Khi có obstacle, state tại obstacle phải được đặt bằng `0`. Những ô phía sau vẫn có thể nhận giá trị từ hướng còn lại.

=== Maximum Subarray và Kadane

Gọi `ending[i]` là tổng lớn nhất của một subarray bắt buộc kết thúc tại `i`.

Có hai lựa chọn:

1. Bắt đầu một subarray mới chỉ gồm `a[i]`.
2. Nối `a[i]` vào subarray tốt nhất kết thúc tại `i-1`.

Do đó:

$ "ending"[i] = max(a[i], "ending"[i-1] + a[i]) $

Kết quả toàn cục là `max(ending[i])`.

```python
def max_subarray(a):
    best_ending = best = a[0]
    for x in a[1:]:
        best_ending = max(x, best_ending + x)
        best = max(best, best_ending)
    return best
```

Trace Kadane trên dãy $-2, 3, -1, 4$:

#table(columns: (auto, auto, auto, auto, auto), align: center,
  [Index], [0], [1], [2], [3],
  [`a[i]`], [−2], [3], [−1], [4],
  [`best_ending`], [−2], [3], [2], [6],
  [`best`], [−2], [3], [3], [6],
)

*Invariant:* sau khi xử lý index `i`, `best_ending` là tổng lớn nhất của subarray kết thúc đúng tại `i`. `best` là tổng lớn nhất trong toàn bộ prefix đã duyệt.

#note("Không khởi tạo bằng 0")[Nếu mọi phần tử âm, khởi tạo `best = 0` sẽ trả về một đáp án không hợp lệ khi đề yêu cầu subarray không rỗng. Khởi tạo từ `a[0]` xử lý đúng trường hợp này.]

= Knapsack và Subset DP

== 0/1 Knapsack

Có `n` item. Item `i` có weight `w[i]` và value `v[i]`. Mỗi item được dùng tối đa một lần. Ta muốn maximize tổng value mà tổng weight không vượt quá capacity `W`.

State hai chiều:

`dp[i][c]` là value lớn nhất khi chỉ xét `i` item đầu và capacity là `c`.

Với item cuối:

$ "dp"[i][c] = max("dp"[i-1][c], "dp"[i-1][c-w_i] + v_i) $

Lựa chọn thứ hai chỉ hợp lệ khi `c >= w_i`.

#table(columns: (auto, 1fr, auto), align: left,
  [Lựa chọn], [Ý nghĩa], [Giá trị],
  [Không chọn item $i$], [Capacity giữ nguyên.], [`dp[i-1][c]`],
  [Chọn item $i$], [Trả $w_i$ capacity, nhận $v_i$.], [`dp[i-1][c-w_i] + v_i`],
)

=== Nén chiều capacity

Khi nén bảng về một mảng `dp[c]`, thứ tự duyệt capacity là phần quyết định ý nghĩa của transition.

- Duyệt `c` giảm dần để state `dp[c-w]` vẫn là kết quả trước khi xét item hiện tại.
- Duyệt `c` tăng dần sẽ cho phép kết quả vừa cập nhật tiếp tục được dùng trong cùng lượt item, biến bài toán thành unbounded knapsack.

```python
def knapsack_01(weights, values, capacity):
    dp = [0] * (capacity + 1)
    for w, v in zip(weights, values):
        for c in range(capacity, w - 1, -1):
            dp[c] = max(dp[c], dp[c - w] + v)
    return dp[capacity]
```

*Ví dụ.* Ba item $(w, v)$ là $(1, 1)$, $(3, 4)$, $(4, 5)$ và $W = 4$:

#table(columns: (auto, auto, auto, auto, auto, auto), align: center,
  [Capacity], [0], [1], [2], [3], [4],
  [Ban đầu], [0], [0], [0], [0], [0],
  [Sau $(1,1)$], [0], [1], [1], [1], [1],
  [Sau $(3,4)$], [0], [1], [1], [4], [5],
  [Sau $(4,5)$], [0], [1], [1], [4], [5],
)

=== Reconstruct lời giải

Muốn biết item nào được chọn, giữ bảng hai chiều rồi đi ngược từ `dp[n][W]`.

#flow([reconstruct(dp)],
  [Bắt đầu tại $i = n$, $c = W$.],
  [Nếu `dp[i][c] != dp[i-1][c]` thì item $i$ được chọn, giảm $c$ đi $w_i$.],
  [Giảm $i$ và lặp lại đến khi $i = 0$.],
)

```python
def knapsack_items(weights, values, capacity):
    n = len(weights)
    dp = [[0] * (capacity + 1) for _ in range(n + 1)]
    for i, (w, v) in enumerate(zip(weights, values), 1):
        for c in range(capacity + 1):
            dp[i][c] = dp[i - 1][c]
            if c >= w:
                dp[i][c] = max(dp[i][c], dp[i - 1][c - w] + v)
    chosen, c = [], capacity
    for i in range(n, 0, -1):
        if dp[i][c] != dp[i - 1][c]:
            chosen.append(i - 1)
            c -= weights[i - 1]
    return dp[n][capacity], chosen[::-1]
```

== Unbounded Knapsack và Coin Change

Nếu mỗi item được dùng nhiều lần, recurrence vẫn có hai lựa chọn nhưng trạng thái chọn item quay về cùng loại item thay vì chỉ xét prefix trước đó.

Với minimum coin count:

$ "dp"[x] = min_(c in "coins", c <= x) ("dp"[x-c] + 1) $

Base case là `dp[0] = 0`. Những amount không thể tạo được giữ giá trị `INF`.

```python
def min_coins(coins, target):
    INF = target + 1
    dp = [INF] * (target + 1)
    dp[0] = 0
    for coin in coins:
        for amount in range(coin, target + 1):
            dp[amount] = min(dp[amount], dp[amount - coin] + 1)
    return -1 if dp[target] == INF else dp[target]
```

=== Đếm combination hay sequence

Hai bài Coin Change thường khác nhau ở thứ tự vòng lặp.

- Nếu coin loop ở ngoài, ta thêm từng loại coin một. Cách đếm thường không phân biệt thứ tự các coin.
- Nếu amount loop ở ngoài, mỗi state thử mọi coin làm bước cuối. Cách đếm thường phân biệt thứ tự.

#table(
  columns: (1fr, 1fr, 1fr),
  [Target = 3], [Combination], [Sequence],
  [1 + 1 + 1], [Đếm một lần], [Đếm một lần],
  [1 + 2], [Đếm một lần], [Đếm `1,2` và `2,1`],
  [Tổng], [2], [3],
)

== Subset Sum

Subset Sum hỏi có tồn tại subset nào có tổng bằng `target` hay không. Boolean DP:

`reachable[s]` có nghĩa có thể chọn một số item đã xử lý để tạo tổng `s`.

Với mỗi item `x`, duyệt tổng từ `target` xuống `x`. Chiều giảm đảm bảo mỗi item chỉ đóng góp một lần.

```python
def subset_sum(a, target):
    reachable = [False] * (target + 1)
    reachable[0] = True
    for x in a:
        for s in range(target, x - 1, -1):
            reachable[s] |= reachable[s - x]
    return reachable[target]
```

== Bitmask DP

Khi `n` nhỏ, subset được biểu diễn bằng bitmask. Bit `i` bằng 1 nếu phần tử `i` đã được chọn. Có `2^n` mask.

#table(
  columns: (auto, auto, auto, auto, auto),
  [mask], [000], [001], [101], [111],
  [Subset], [rỗng], [{0}], [{0,2}], [{0,1,2}],
  [Số phần tử], [0], [1], [2], [3],
)

Một state thường cần thêm endpoint hoặc resource. Ví dụ Hamiltonian path trên một subset:

`dp[mask][v]` là chi phí nhỏ nhất để đi qua chính xác các node trong `mask` và kết thúc tại `v`.

Transition thử node `u` đứng trước `v`. Ta bỏ bit `v` để lấy state trước đó.

```python
def subset_path_dp(n, cost):
    INF = float("inf")
    dp = [[INF] * n for _ in range(1 << n)]
    for v in range(n):
        dp[1 << v][v] = 0

    for mask in range(1 << n):
        for v in range(n):
            if not (mask & (1 << v)):
                continue
            prev_mask = mask ^ (1 << v)
            for u in range(n):
                if prev_mask & (1 << u):
                    dp[mask][v] = min(
                        dp[mask][v],
                        dp[prev_mask][u] + cost[u][v],
                    )
    return min(dp[(1 << n) - 1])
```

Time thường là $O(2^n dot n^2)$ và memory $O(2^n dot n)$. Đây là exponential DP. Constraint của `n` phải nhỏ.

= Sequence DP

== Longest Increasing Subsequence

LIS tìm subsequence tăng nghiêm ngặt dài nhất. Các phần tử được chọn giữ nguyên thứ tự nhưng không nhất thiết đứng liền nhau.

=== DP O(n²)

`dp[i]` là độ dài LIS kết thúc đúng tại `i`. Mọi predecessor hợp lệ `j` cần thỏa `j < i` và `a[j] < a[i]`.

$ "dp"[i] = 1 + max_(j < i, a[j] < a[i]) "dp"[j] $

Nếu không có predecessor, `dp[i] = 1`.

```python
def lis_quadratic(a):
    dp = [1] * len(a)
    for i in range(len(a)):
        for j in range(i):
            if a[j] < a[i]:
                dp[i] = max(dp[i], dp[j] + 1)
    return max(dp, default=0)
```

=== Tối ưu O(n log n)

Dùng mảng `tails`. `tails[k]` là giá trị kết thúc nhỏ nhất trong các increasing subsequence có độ dài `k+1` đã gặp.

Với mỗi `x`, tìm vị trí đầu tiên `p` có `tails[p] >= x`. Thay giá trị tại `p` bằng `x`. Nếu không có vị trí đó, nối `x` vào cuối.

Trace trên input `[3, 1, 2, 5]`:

#table(columns: (auto, auto, auto, 1fr), align: left,
  [Giá trị đọc], [`tails` trước], [`tails` sau], [Thao tác],
  [3], [rỗng], [`[3]`], [Nối vào cuối.],
  [1], [`[3]`], [`[1]`], [Thay 3 bằng 1.],
  [2], [`[1]`], [`[1, 2]`], [Nối vào cuối.],
  [5], [`[1, 2]`], [`[1, 2, 5]`], [Nối vào cuối.],
)

```python
def lis_length(a):
    tails = []
    for x in a:
        lo, hi = 0, len(tails)
        while lo < hi:
            mid = (lo + hi) // 2
            if tails[mid] < x:
                lo = mid + 1
            else:
                hi = mid
        if lo == len(tails):
            tails.append(x)
        else:
            tails[lo] = x
    return len(tails)
```

Với LIS strict, dùng `lower_bound` để tìm phần tử đầu tiên `>= x`. Với longest non-decreasing subsequence, dùng `upper_bound` để tìm phần tử đầu tiên `> x`.

#note("tails không phải LIS")[Mảng `tails` lưu các đầu mút tối ưu theo độ dài. Nó không nhất thiết là một subsequence thực tế của input. Muốn reconstruct LIS, cần lưu predecessor hoặc index đại diện.]

== Longest Common Subsequence

Với hai sequence `A` và `B`, `dp[i][j]` là độ dài LCS của hai prefix `A[:i]` và `B[:j]`.

Nếu hai ký tự cuối giống nhau, ta lấy đường chéo cộng 1. Nếu khác nhau, bỏ ký tự cuối của một trong hai prefix và lấy kết quả tốt hơn.

$"dp"[i][j] = "dp"[i-1][j-1] + 1$ nếu $A[i-1] = B[j-1]$.

$"dp"[i][j] = max("dp"[i-1][j], "dp"[i][j-1])$ nếu khác nhau.

Bảng LCS của `A = "ACB"` và `B = "AB"`:

#table(columns: (auto, auto, auto, auto), align: center,
  [], [rỗng], [A], [B],
  [rỗng], [0], [0], [0],
  [A], [0], [1], [1],
  [C], [0], [1], [1],
  [B], [0], [1], [2],
)

Reconstruct bắt đầu từ ô cuối: nếu hai ký tự giống nhau thì lấy ký tự đó và đi chéo, nếu không thì đi về ô lân cận có giá trị lớn hơn.

```python
def lcs(a, b):
    n, m = len(a), len(b)
    dp = [[0] * (m + 1) for _ in range(n + 1)]
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            if a[i - 1] == b[j - 1]:
                dp[i][j] = dp[i - 1][j - 1] + 1
            else:
                dp[i][j] = max(dp[i - 1][j], dp[i][j - 1])
    return dp[n][m]
```

Time $O(n m)$, space $O(n m)$. Nếu chỉ cần độ dài, hai hàng là đủ và memory giảm xuống $O(min(n,m))$. Nếu cần reconstruct sequence, phải giữ decision hoặc dùng thuật toán chia để trị như Hirschberg.

== Edit Distance

Edit Distance tối thiểu số operation để biến `A` thành `B`. Các operation phổ biến là insert, delete và replace.

`dp[i][j]` là số operation tối thiểu để biến prefix dài `i` của `A` thành prefix dài `j` của `B`.

- Insert: `dp[i][j-1] + 1`.
- Delete: `dp[i-1][j] + 1`.
- Replace hoặc match: `dp[i-1][j-1] + cost`.

Base case: `dp[i][0] = i` và `dp[0][j] = j`.

#table(columns: (auto, auto, 1fr), align: left,
  [Predecessor], [Operation], [Chi phí],
  [Trên: `dp[i-1][j]`], [Delete `A[i-1]`.], [1],
  [Trái: `dp[i][j-1]`], [Insert `B[j-1]`.], [1],
  [Chéo: `dp[i-1][j-1]`], [Match hoặc replace.], [0 nếu giống, 1 nếu khác],
)

```python
def edit_distance(a, b):
    prev = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        cur = [i] + [0] * len(b)
        for j, y in enumerate(b, 1):
            cur[j] = min(prev[j] + 1,              # delete
                         cur[j - 1] + 1,           # insert
                         prev[j - 1] + (x != y))   # match / replace
        prev = cur
    return prev[-1]
```

*Ví dụ.* `edit_distance("kitten", "sitting")` bằng 3: thay `k` bằng `s`, thay `e` bằng `i`, thêm `g`.

= Interval DP và Partition DP

== Interval DP

Interval DP dùng state `[l][r]` đại diện cho một đoạn liên tiếp. Transition thường thử một điểm chia `k` hoặc chọn operation cuối cùng.

Một thứ tự tính an toàn là theo độ dài interval tăng dần. Khi tính đoạn `[l,r]`, các đoạn con ngắn hơn đã được tính.

```python
for length in range(1, n + 1):
    for left in range(n - length + 1):
        right = left + length - 1
        dp[left][right] = best_transition(left, right, dp)
```

*Ví dụ: matrix chain multiplication.* Ma trận thứ $i$ có kích thước `p[i] × p[i+1]`. Chọn cách đặt ngoặc sao cho số phép nhân scalar nhỏ nhất.

```python
def matrix_chain(p):
    n = len(p) - 1
    dp = [[0] * n for _ in range(n)]
    for length in range(2, n + 1):
        for l in range(n - length + 1):
            r = l + length - 1
            dp[l][r] = min(dp[l][k] + dp[k + 1][r] + p[l] * p[k + 1] * p[r + 1]
                           for k in range(l, r))
    return dp[0][n - 1] if n else 0
```

Với `p = [10, 30, 5, 60]`: $(A B) C$ tốn 4500 phép nhân, còn $A (B C)$ tốn 27000.

=== Chọn split point

Với bài toán merge, một transition tổng quát có dạng:

$ "dp"[l][r] = min_(l <= k < r) ("dp"[l][k] + "dp"[k+1][r] + "cost"(l,k,r)) $

Có $O(n^2)$ interval và $O(n)$ split point mỗi interval, nên complexity cơ bản là $O(n^3)$.

=== Burst Balloons

Một cách nhìn quan trọng là chọn *operation cuối cùng* thay vì operation đầu tiên. Nếu balloon `k` là balloon cuối cùng bị nổ trong interval `[l,r]`, hai phía `[l,k-1]` và `[k+1,r]` đã được xử lý trước đó. Lúc đó hai balloon biên mới là hàng xóm của `k`.

Đây là ví dụ điển hình cho việc thay đổi góc nhìn giúp transition có các subproblem độc lập.

== Partition DP

Partition DP chia prefix thành nhiều đoạn. `dp[i][k]` có thể là chi phí nhỏ nhất để chia prefix kết thúc tại `i` thành `k` nhóm.

Transition thường chọn điểm bắt đầu `j` của nhóm cuối:

$ "dp"[i][k] = min_(j < i) ("dp"[j][k-1] + "cost"(j+1,i)) $

Mỗi state có thể xét $O(n)$ điểm chia. Nếu số nhóm tối đa là `K`, complexity cơ bản thường là $O(K n^2)$.

= Tree DP và DAG DP

== Tree DP

Rooted tree có cấu trúc recursive. Một subtree được giải độc lập khi biết state ở root của subtree. Vì vậy, nhiều Tree DP dùng postorder để tính child trước parent.

Bài toán Maximum Weight Independent Set trên tree: chọn các node sao cho không có hai node kề nhau, maximize tổng weight.

Với node `u`, định nghĩa:

- `take[u]`: lời giải tốt nhất khi chọn `u`.
- `skip[u]`: lời giải tốt nhất khi không chọn `u`.

Nếu chọn `u`, không được chọn child. Nếu bỏ `u`, mỗi child được chọn trạng thái tốt hơn.

$ "take"[u] = "weight"[u] + sum_(v in "children"(u)) "skip"[v] $

$ "skip"[u] = sum_(v in "children"(u)) max("take"[v], "skip"[v]) $

#tree(
  N("u", h: true,
    N("v", N("a"), N("b")),
    N("w", N("c"), N("d"))),
  [Khi chọn node u, mọi child v và w bắt buộc ở trạng thái skip.],
)

```python
def tree_dp(u, parent):
    take = weight[u]
    skip = 0
    for v in adj[u]:
        if v == parent:
            continue
        child_take, child_skip = tree_dp(v, u)
        take += child_skip
        skip += max(child_take, child_skip)
    return take, skip
```

Time $O(n)$ vì mỗi node được xử lý một lần. Recursion depth có thể lên đến `n` trên một chain. Với input rất lớn, nên dùng iterative DFS để lấy postorder rồi xử lý ngược.

== Rerooting DP

Một số bài hỏi đáp án cho mọi node khi xem mỗi node lần lượt là root. Chạy một DFS riêng cho từng root sẽ mất $O(n^2)$.

Rerooting dùng hai lượt:

1. Bottom-up: tính đóng góp từ subtree của từng node.
2. Top-down: truyền thông tin từ parent sang child, loại đóng góp của child khỏi đáp án parent rồi thêm phần còn lại.

#table(columns: (auto, auto, auto, 1fr), align: left,
  [Lượt], [Thứ tự], [Hướng thông tin], [Kết quả],
  [1], [Postorder], [Child → parent], [`size[u]` và đáp án tại root.],
  [2], [Preorder], [Parent → child], [`ans[v]` cho mọi node.],
)

Ví dụ tính tổng khoảng cách từ mỗi node đến mọi node khác. Gọi `size[u]` là số node trong subtree và `ans[u]` là tổng khoảng cách từ `u`.

Khi root chuyển từ `u` sang child `v`, các node trong subtree `v` gần hơn một edge. Các node còn lại xa hơn một edge.

$ "ans"[v] = "ans"[u] - "size"[v] + (n - "size"[v]) $

Đây là transition O(1) cho mỗi edge sau khi đã có `size` và đáp án ở root.

```python
def sum_distances(adj):
    n = len(adj)
    parent, order = [-1] * n, [0]
    for u in order:                     # order dài dần: BFS từ root 0.
        for v in adj[u]:
            if v != parent[u]:
                parent[v] = u
                order.append(v)
    size, ans = [1] * n, [0] * n
    for u in reversed(order[1:]):       # Bottom-up.
        p = parent[u]
        size[p] += size[u]
    ans[0] = sum(size[1:])
    for v in order[1:]:                 # Top-down.
        ans[v] = ans[parent[v]] + n - 2 * size[v]
    return ans
```

== DAG DP

Nếu dependency graph là DAG, ta có thể tính DP theo topological order. Ví dụ longest path trên DAG:

`dp[v]` là độ dài longest path kết thúc tại `v`.

$ "dp"[v] = max_(u -> v) ("dp"[u] + "weight"(u,v)) $

Không cần Dijkstra vì edge weight có thể âm. DAG không có cycle, nên topological order vẫn cho phép tính một lần.

*Đếm số path trong DAG* từ $s$: `ways[s] = 1`, mỗi node cộng dồn `ways` của mọi predecessor theo topological order.

```python
def count_paths(adj, s, t):
    indeg = [0] * len(adj)
    for u in range(len(adj)):
        for v in adj[u]:
            indeg[v] += 1
    order = [u for u in range(len(adj)) if indeg[u] == 0]
    ways = [0] * len(adj)
    ways[s] = 1
    for u in order:
        for v in adj[u]:
            ways[v] += ways[u]
            indeg[v] -= 1
            if indeg[v] == 0:
                order.append(v)
    return ways[t]
```

= Digit DP

== State với prefix chữ số

Digit DP đếm số integer trong một đoạn thỏa điều kiện về chữ số. Để đếm số hợp lệ trong `[L,R]`, thường định nghĩa `F(N)` là số integer trong `[0,N]` thỏa điều kiện rồi tính:

$ F(R) - F(L-1) $

State thường gồm:

- `pos`: vị trí digit đang xử lý.
- `tight`: prefix hiện tại có còn bằng prefix của bound hay không.
- `started`: đã gặp chữ số khác 0 ở vị trí có ý nghĩa hay chưa.
- `extra`: remainder, số lượng digit đặc biệt hoặc trạng thái automaton.

#table(columns: (auto, auto, auto), align: left,
  [`tight` hiện tại], [Digit $d$ được chọn], [`tight` tiếp theo],
  [True], [$d <$ digit của bound], [False],
  [True], [$d =$ digit của bound], [True],
  [False], [$0$ đến $9$], [False],
)

Nếu `tight=True`, digit hiện tại không được vượt digit tương ứng của `N`. Nếu chọn digit nhỏ hơn, state tiếp theo chuyển sang `tight=False`.

== Leading zero

Không phải mọi số 0 ở đầu đều là digit thật. Ví dụ số 7 có thể được biểu diễn thành `0007` khi bound có bốn chữ số. Nếu bài toán đếm số lần xuất hiện digit 0, các số 0 padding không được tính như digit của số 7.

Cờ `started` giúp phân biệt padding zero với zero nằm trong biểu diễn thực tế.

== Remainder DP

Nếu cần đếm số chia hết cho `k`, thêm `remainder` vào state:

`next_remainder = (remainder * 10 + digit) % k`

Số state xấp xỉ `digits × 2 × 2 × k`, bỏ qua các chiều phụ khác. Đây là cách kết hợp finite automaton với digit DP.

== Ví dụ: tổng chữ số chia hết cho k

```python
from functools import lru_cache

def count_digit_sum(n, k):              # Đếm x trong [0, n].
    if n < 0:
        return 0
    digits = list(map(int, str(n)))

    @lru_cache(maxsize=None)
    def go(pos, rem, tight):
        if pos == len(digits):
            return int(rem == 0)
        limit = digits[pos] if tight else 9
        return sum(go(pos + 1, (rem + d) % k, tight and d == limit)
                   for d in range(limit + 1))

    return go(0, 0, True)
```

Ở bài này số 0 padding không đổi tổng chữ số, nên không cần cờ `started`. Đáp án trên $[L, R]$ là `count_digit_sum(R, k) - count_digit_sum(L - 1, k)`.

= DP Optimization

== Prefix Sum trong transition

Nếu recurrence có dạng:

$ "dp"[i] = min_(j < i) ("dp"[j] + sum(j+1,i)) $

ta có thể dùng prefix sum để tính `sum(j+1,i)` trong O(1). Điều này không làm giảm số transition, nhưng giảm chi phí mỗi transition.

== Monotonic Queue Optimization

Nếu mỗi state chỉ xét một cửa sổ trượt `[i-k, i-1]`, có thể giữ các candidate trong deque đơn điệu. Candidate bị dominate có thể loại bỏ vĩnh viễn.

*Ví dụ.* `dp[i] = a[i] + min(dp[i-k], ..., dp[i-1])`, `dp[0] = a[0]`.

#flow([Mỗi vị trí $i$],
  [Bỏ ở đầu deque các index nhỏ hơn $i - k$.],
  [Đầu deque là index có `dp` nhỏ nhất, dùng để tính `dp[i]`.],
  [Bỏ ở cuối deque các index có `dp` không nhỏ hơn `dp[i]`.],
  [Thêm $i$ vào cuối.],
)

```python
from collections import deque

def min_cost_window(a, k):
    dp = [0] * len(a)
    dp[0] = a[0]
    q = deque([0])
    for i in range(1, len(a)):
        if q[0] < i - k:
            q.popleft()
        dp[i] = a[i] + dp[q[0]]
        while q and dp[q[-1]] >= dp[i]:
            q.pop()
        q.append(i)
    return dp[-1]
```

Mỗi index vào và ra deque nhiều nhất một lần, nên tổng time là $O(n)$.

== Divide and Conquer DP Optimization

Dùng khi recurrence có dạng:

$ "dp"[k][i] = min_(j < i) ("dp"[k-1][j] + "cost"(j,i)) $

và vị trí tối ưu `opt[k][i]` không giảm theo `i`. Khi đó, ta tính một khoảng state bằng divide and conquer và giới hạn miền tìm kiếm của các state con.

Không được áp dụng chỉ vì recurrence có dạng minimum. Tính đơn điệu của argmin phải được chứng minh từ cost hoặc một điều kiện cấu trúc.

== Knuth Optimization

Một số interval DP có thể giảm từ $O(n^3)$ xuống $O(n^2)$ khi thỏa các điều kiện như quadrangle inequality và monotonicity của optimal split.

Nếu `opt[l][r]` là vị trí chia tối ưu, cấu trúc cần có thường cho phép giới hạn:

$ "opt"[l][r-1] <= "opt"[l][r] <= "opt"[l+1][r] $

Đây là điều kiện của một lớp bài toán cụ thể, không phải tính chất phổ quát của interval DP.

== Convex Hull Trick

Nếu transition có dạng:

$ "dp"[i] = min_j (m_j x_i + b_j) $

mỗi candidate `j` là một line. Thay vì thử mọi `j`, duy trì lower hull của các line để trả lời query minimum.

- Slope đơn điệu và query x đơn điệu: có thể dùng deque.
- Slope hoặc query không đơn điệu: dùng Li Chao Tree hoặc cấu trúc phù hợp.

#note("Tối ưu sau khi có recurrence đúng")[Hãy viết recurrence đơn giản trước. Tối ưu hóa làm proof và implementation khó hơn. Mỗi optimization cần có điều kiện áp dụng và một proof riêng.]

= Correctness, Complexity và Debugging

== Chứng minh correctness

Một proof DP có thể chia thành ba phần.

1. *State meaning*: chứng minh state thực sự đại diện đúng subproblem đã định nghĩa.
2. *Transition*: chứng minh mọi lựa chọn hợp lệ đều được xét và transition không ghép các subproblem không tương thích.
3. *Evaluation*: chứng minh base case đúng và dependency được tính trước state hiện tại.

Với bottom-up DP, induction theo evaluation order là cách chứng minh tự nhiên. Với top-down DP, có thể dùng induction theo measure giảm nghiêm ngặt như độ dài prefix hoặc số item còn lại.

== Complexity

Time complexity thường được tính bằng:

$ "number" "of" "states" times "transitions" "per" "state" times "cost" "per" "transition" $

Space complexity gồm bảng/cache và call stack. Khi state có nhiều chiều, phải nhân kích thước các chiều lại để ước lượng memory.

#table(
  columns: (auto, 1fr, 1fr),
  [Dạng], [Số state], [Transition mỗi state],
  [1D prefix], [$O(n)$], [$O(1)$ hoặc $O(n)$],
  [2D sequence], [$O(n m)$], [$O(1)$],
  [Knapsack], [$O(n W)$], [$O(1)$],
  [Bitmask endpoint], [$O(2^n dot n)$], [$O(n)$],
  [Interval], [$O(n^2)$], [$O(n)$],
  [Tree DP], [$O(n)$], [Tổng theo degree],
  [Digit DP], [Digits × flags × extra states], [Số digit thử],
)

== Checklist debug

- State có mô tả đúng một subproblem hay không?
- Base case có xử lý input rỗng và boundary không?
- Transition có xét đầy đủ lựa chọn không?
- Có trường hợp một item bị dùng nhiều lần ngoài ý muốn không?
- Strictly increasing có bị nhầm với non-decreasing không?
- Giá trị `INF` có đủ lớn và không gây overflow không?
- Kích thước bảng có phù hợp constraint không?
- Reconstruct có cần lưu predecessor hoặc decision không?
- Recursion depth có thể vượt giới hạn runtime không?
