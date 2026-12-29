// Graph Theory - build: typst compile graph_theory.typ

// ===== Page và text =====
#set document(title: "Graph Theory")
#set page(paper: "a4", margin: (x: 2.4cm, y: 2.4cm), numbering: "1")
#set text(font: "Libertinus Serif", size: 11pt, lang: "vi")
#set par(justify: true, leading: 0.62em, spacing: 0.95em)
#set heading(numbering: "1.1")
#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  block(below: 1em, it)
}
#show heading: set block(above: 1.3em, below: 0.8em)
#set list(indent: 0.8em)
#set enum(indent: 0.8em)

// ===== Code block: chỗ duy nhất có syntax color =====
#show raw: set text(font: "DejaVu Sans Mono")
#show raw.where(block: true): it => block(
  width: 100%, fill: luma(247), stroke: 0.6pt + luma(205),
  radius: 3pt, inset: 9pt, text(size: 8.4pt, it),
)

// ===== Table và figure =====
#set table(stroke: 0.6pt + black, inset: (x: 6pt, y: 4.5pt), align: left)
#show table: set text(size: 9.5pt)
#show table: set par(justify: false)
#set figure(gap: 0.7em)
#show figure: set block(above: 1.2em, below: 1.2em, breakable: false)
#show figure.caption: set text(size: 9.8pt)

#let tbl(header, ..rows, cols: auto) = block(above: 1em, below: 1em, breakable: false, align(center, table(
  columns: if cols == auto { header.len() } else { cols },
  table.header(..header.map(h => strong[#h])),
  ..rows.pos().flatten().map(c => [#c]),
)))

#let note(title, body) = block(
  width: 100%, fill: luma(232), inset: 10pt, radius: 3pt,
  above: 1em, below: 1em,
)[*#title.* #body]

#let flow(name) = block(below: 0.6em, sticky: true)[*Flow: #name*]
#let sub(name) = block(above: 1em, below: 0.6em, sticky: true)[*#name*]

// ===== Graph drawing =====
// state: mỗi ký tự ứng với một node
//   .  chưa thăm     f  frontier     c  đang xử lý     d  đã xong     a  đáp án
//   1 2 3 4  màu trong bài graph coloring
#let palette = (
  ".": white, "f": rgb("#ffe9b8"), "c": rgb("#ffb627"),
  "d": rgb("#cfe8cf"), "a": rgb("#ffc55c"),
  "W": white, "G": luma(175), "B": black,
  "1": rgb("#ffc55c"), "2": rgb("#a9d3f5"), "3": rgb("#b8e3b0"), "4": rgb("#e3c3ee"),
)

#let estyles = (
  n: 0.6pt + luma(120),
  t: 2.2pt + black,
  b: (paint: black, thickness: 1.1pt, dash: "dashed"),
  x: (paint: luma(185), thickness: 0.6pt, dash: "dotted"),
  c: (paint: black, thickness: 1.1pt, dash: "dotted"),
)

// edges: (u, v) hoặc (u, v, weight)
// es: dictionary "u-v" -> n (thường), t (đậm), b (nét đứt), x (đã xoá), c (ứng viên)
#let graph(
  pos, edges, state: none, es: (:), aux: none, names: none,
  directed: false, unit: 1.05cm, size: 0.52cm, below: (),
) = {
  let pad = 0.62cm
  let xs = pos.map(p => p.at(0))
  let ys = pos.map(p => p.at(1))
  let w = calc.max(..xs) * unit + 2 * pad
  let h = calc.max(..ys) * unit + 2 * pad
  let pt(i) = (pos.at(i).at(0) * unit + pad, pos.at(i).at(1) * unit + pad)
  let dirs = edges.map(e => str(e.at(0)) + "-" + str(e.at(1)))
  box(width: w, height: h, {
    for e in edges {
      let (u, v) = (e.at(0), e.at(1))
      let key = str(u) + "-" + str(v)
      let kind = es.at(key, default: "n")
      let (x1, y1) = pt(u)
      let (x2, y2) = pt(v)
      let dx = (x2 - x1) / 1cm
      let dy = (y2 - y1) / 1cm
      let len = calc.sqrt(dx * dx + dy * dy)
      let (ux, uy) = (dx / len, dy / len)
      // hai cạnh ngược chiều thì dời sang hai bên
      let off = if directed and (str(v) + "-" + str(u)) in dirs { 0.09cm } else { 0cm }
      let (ox, oy) = (-uy * off, ux * off)
      let r = size / 2 + 0.03cm
      let a = (x1 + ox + ux * r, y1 + oy + uy * r)
      let b = (x2 + ox - ux * r, y2 + oy - uy * r)
      place(top + left, line(start: a, end: b, stroke: estyles.at(kind)))
      if directed {
        let s = 0.17cm
        let base = (b.at(0) - ux * s, b.at(1) - uy * s)
        place(top + left, polygon(
          fill: if kind == "x" { luma(185) } else { black },
          b,
          (base.at(0) - uy * s * 0.5, base.at(1) + ux * s * 0.5),
          (base.at(0) + uy * s * 0.5, base.at(1) - ux * s * 0.5),
        ))
      }
      if e.len() > 2 {
        let t = if off > 0cm { 0.62 } else { 0.5 }
        let mx = x1 + (x2 - x1) * t + ox * 2
        let my = y1 + (y2 - y1) * t + oy * 2
        place(top + left, dx: mx - 0.3cm, dy: my - 0.17cm, box(width: 0.6cm, height: 0.34cm,
          align(center + horizon, box(fill: white, inset: 1.2pt, text(size: 7.5pt)[#e.at(2)]))))
      }
    }
    for i in range(pos.len()) {
      let (x, y) = pt(i)
      let s = if state == none { "." } else { state.at(i) }
      let label = if names == none { str(i) } else { names.at(i) }
      let wide = if label.len() > 2 { size * 1.9 } else { size }
      place(top + left, dx: x - wide / 2, dy: y - size / 2, rect(
        width: wide, height: size, radius: 3pt, inset: 0pt,
        fill: palette.at(s),
        stroke: if s == "c" { 1.6pt + black } else { 0.7pt + black },
        align(center + horizon, text(size: 7.8pt, fill: if s == "B" { white } else { black }, label)),
      ))
      if aux != none and aux.at(i) != "" {
        let dy = if i in below { y + size / 2 + 0.03cm } else { y - size / 2 - 0.31cm }
        place(top + left, dx: x - 0.6cm, dy: dy, box(width: 1.2cm, height: 0.28cm,
          align(center + horizon, text(size: 7.2pt, weight: "bold", aux.at(i)))))
      }
    }
  })
}

// Lưới các panel, mỗi panel là (chú thích, hình)
#let panels(cols, ..items) = grid(
  columns: cols, column-gutter: 8pt, row-gutter: 10pt, align: center + bottom,
  ..items.pos().map(p => stack(spacing: 4pt, p.at(1), text(size: 8.6pt, style: "italic", p.at(0)))),
)

// Line chart không dùng color: phân biệt bằng kiểu nét
#let chart(xs, series, ymax, ylabels, xlabel: "", w: 11cm, h: 5cm) = {
  let dashes = (none, "dashed", "dotted", "dash-dotted")
  let x0 = 1.3cm
  let X(i) = x0 + w * i / (xs.len() - 1)
  let Y(v) = h - h * v / ymax + 0.2cm
  box(width: w + x0 + 3.4cm, height: h + 1.2cm, {
    place(top + left, line(start: (x0, Y(0)), end: (x0 + w, Y(0)), stroke: 0.7pt))
    place(top + left, line(start: (x0, Y(0)), end: (x0, Y(ymax)), stroke: 0.7pt))
    for (v, l) in ylabels {
      place(top + left, dx: 0cm, dy: Y(v) - 0.14cm, box(width: x0 - 0.15cm, align(right, text(size: 7.5pt, l))))
    }
    for (i, x) in xs.enumerate() {
      place(top + left, dx: X(i) - 0.4cm, dy: Y(0) + 0.1cm, box(width: 0.8cm, align(center, text(size: 7.5pt)[#x])))
    }
    place(top + left, dx: x0 + w / 2 - 1cm, dy: Y(0) + 0.5cm, box(width: 2cm, align(center, text(size: 8pt, xlabel))))
    for (k, s) in series.enumerate() {
      let st = (thickness: 1.1pt, paint: black, dash: dashes.at(k))
      for i in range(xs.len() - 1) {
        place(top + left, line(start: (X(i), Y(s.at(1).at(i))), end: (X(i + 1), Y(s.at(1).at(i + 1))), stroke: st))
      }
      let ly = 0.3cm + k * 0.45cm
      place(top + left, line(start: (x0 + w + 0.4cm, ly), end: (x0 + w + 1.2cm, ly), stroke: st))
      place(top + left, dx: x0 + w + 1.35cm, dy: ly - 0.14cm, text(size: 8pt, s.at(0)))
    }
  })
}

// ===== Title page =====
#page(numbering: none)[
  #v(7cm)
  #align(center)[
    #text(size: 26pt, weight: "bold")[Graph Theory]
    #v(1.2cm)
    Lý thuyết, operation flow và pseudocode cho 25+ algorithm trên graph.
  ]
]

#heading(numbering: none, outlined: false)[Mục lục]
#{
  set text(size: 10pt)
  show outline.entry.where(level: 1): set block(above: 0.8em)
  outline(title: none, depth: 2, indent: auto)
}

= Foundations

== Định nghĩa

*Graph* $G = (V, E)$ gồm tập *node* (vertex) $V$ và tập *edge* $E$ nối các node. Graph mô tả quan hệ giữa các đối tượng: thành phố và con đường, người dùng và quan hệ bạn bè, task và dependency. Khi một bài toán phát biểu được thành "cái gì nối với cái gì", các algorithm trong tài liệu này dùng được ngay.

Trong toàn bộ tài liệu, $V$ và $E$ cũng được dùng để chỉ số node và số edge khi viết complexity.

#tbl(("Term", "Ý nghĩa"),
  ("Directed / undirected", "Edge có hướng (chỉ đi một chiều) hoặc không có hướng (đi được hai chiều)."),
  ("Weight", "Giá trị gắn trên edge: độ dài, chi phí, capacity."),
  ("Neighbor", [Node `v` là neighbor của `u` nếu có edge từ `u` đến `v`.]),
  ("Degree", "Số edge tại một node. Directed graph tách thành in-degree và out-degree."),
  ("Walk", "Chuỗi node liên tiếp nối nhau bằng edge, được phép lặp."),
  ("Path", "Walk không lặp node. Đây gọi là simple path."),
  ("Cycle", "Path quay về điểm đầu."),
  ("DAG", "Directed acyclic graph: directed graph không có cycle."),
  ("Sparse / dense", [Sparse: $E$ gần với $V$. Dense: $E$ gần với $V^2$.]),
  cols: (32%, 68%),
)

*Handshaking lemma.* Trong undirected graph, mỗi edge góp đúng 1 degree cho mỗi endpoint, nên tổng degree bằng $2E$. Hệ quả: số node có degree lẻ luôn là số chẵn. Tính chất này được dùng lại ở chương Eulerian path. Cũng từ đây, vòng lặp "với mỗi node, duyệt mọi neighbor" chỉ tốn tổng cộng $O(V + E)$ chứ không phải $O(V E)$.

Một simple undirected graph có nhiều nhất $V(V-1)/2$ edge, directed graph có nhiều nhất $V(V-1)$ edge. Một *tree* là undirected graph connected, không có cycle, và có đúng $V - 1$ edge.

== Cách đọc pseudocode và hình

Pseudocode dùng cú pháp gần giống Python. Mỗi algorithm được trình bày theo thứ tự: ý tưởng, lý do đúng, flow từng bước, code, giải thích code, ví dụ, complexity. Tên như `neighbors(u)`, `INF` (infinity) được hiểu theo nghĩa thông thường.

Mỗi panel trong một hình là một bước chạy, đọc từ trái sang phải, từ trên xuống dưới. Màu chỉ dùng để highlight node:

#align(center, grid(columns: 5, column-gutter: 14pt, align: center, row-gutter: 4pt,
  ..(".", "f", "c", "d", "a").map(s => rect(width: 0.52cm, height: 0.52cm, radius: 3pt, fill: palette.at(s), stroke: if s == "c" { 1.6pt } else { 0.7pt })),
  [chưa thăm], [frontier], [đang xử lý], [đã xong], [đáp án],
))

Edge được phân biệt bằng nét vẽ: *nét đậm* là edge được chọn (tree edge, path, đáp án), nét đứt và nét chấm được giải thích ngay dưới từng hình. Nhãn in đậm cạnh node là giá trị phụ như `dist`, `disc/low` hay `in-degree`.

== Graph representation

Cách lưu graph quyết định complexity của mọi thứ phía sau. Xét graph sau ở hai dạng undirected và directed:

#figure(panels((1fr, 1fr),
  ([Undirected], graph(((0, .7), (1.3, 0), (1.3, 1.4), (2.6, .7)), ((0, 1, "5"), (1, 2, "3"), (1, 3, "2"), (0, 3, "9")), unit: 1.4cm)),
  ([Directed], graph(((0, .7), (1.3, 0), (1.3, 1.4), (2.6, .7)), ((0, 1, "5"), (1, 2, "3"), (1, 3, "2"), (0, 3, "9")), unit: 1.4cm, directed: true)),
), caption: [Cùng một tập node và weight, khác nhau ở hướng của edge.])

*Adjacency list* lưu cho mỗi node danh sách neighbor của nó. *Adjacency matrix* lưu một bảng $V times V$, ô `[i][j]` là weight của edge từ `i` đến `j`, hoặc `INF` nếu không có. Với graph undirected ở trên:

#grid(columns: (1fr, 1fr), column-gutter: 10pt, align: top,
  tbl(("Node", "neighbor: weight"), ("0", "{1: 5, 3: 9}"), ("1", "{0: 5, 2: 3, 3: 2}"), ("2", "{1: 3}"), ("3", "{0: 9, 1: 2}")),
  tbl(("", "0", "1", "2", "3"), ([*0*], $infinity$, "5", $infinity$, "9"), ([*1*], "5", $infinity$, "3", "2"), ([*2*], $infinity$, "3", $infinity$, $infinity$), ([*3*], "9", "2", $infinity$, $infinity$)),
)

```py
def build_adj(n, edges, directed=False):
    adj = [[] for _ in range(n)]      # Mỗi node một list rỗng.
    for u, v, w in edges:
        adj[u].append((v, w))
        if not directed:              # Undirected: thêm cả chiều ngược.
            adj[v].append((u, w))
    return adj

def build_matrix(n, edges, directed=False):
    d = [[INF] * n for _ in range(n)]
    for u, v, w in edges:
        d[u][v] = w
        if not directed:
            d[v][u] = w
    return d
```

*Giải thích code.* `[[] for _ in range(n)]` tạo $n$ list độc lập. Nếu viết `[[]] * n` thì cả $n$ phần tử cùng trỏ vào một list, đây là lỗi rất hay gặp trong Python. Undirected edge được lưu hai lần, nên tổng độ dài adjacency list là $2E$.

#tbl(("", "Adjacency list", "Adjacency matrix"),
  ("Memory", $O(V + E)$, $O(V^2)$),
  ("Kiểm tra có edge u, v", [$O(deg u)$ với list, $O(1)$ với hash set], $O(1)$),
  ("Duyệt neighbor của u", $O(deg u)$, $O(V)$),
  ("Hợp với", "sparse graph", "dense graph, Floyd-Warshall"),
)

#note("Lưu ý")[Matrix của undirected graph đối xứng qua main diagonal. Nếu lưu matrix thành array phẳng theo row-major thì index là `from * V + to`. Phải kiểm tra riêng từng toạ độ nằm trong $[0, V)$, vì một toạ độ sai vẫn có thể cho ra index hợp lệ.]

== Map: bài toán nào dùng algorithm nào

#tbl(("Câu hỏi", "Algorithm", "Complexity", "Chương"),
  ("Tới được không, đi theo thứ tự nào?", "BFS, DFS", $O(V + E)$, "2, 3"),
  ("Graph có mấy mảnh?", "BFS, DFS", $O(V + E)$, "4"),
  ("Shortest path, weight bằng nhau", "BFS", $O(V + E)$, "2"),
  ("Shortest path một cặp start, goal", "Bidirectional BFS, Bidirectional Dijkstra", [như BFS, Dijkstra], "2, 5"),
  ([Shortest path, weight $>= 0$], "Dijkstra, A*", $O((V + E) log V)$, "5, 8"),
  ("Shortest path, có weight âm", "Bellman-Ford", $O(V E)$, "6"),
  ("Shortest path mọi cặp node", "Floyd-Warshall", $O(V^3)$, "7"),
  ("Thứ tự theo dependency", "Topological sort", $O(V + E)$, "9"),
  ("Nối mọi node rẻ nhất", "Kruskal, Prim", $O(E log V)$, "10"),
  ("Điểm yếu của network", "Bridge, articulation point", $O(V + E)$, "11"),
  ("Strongly connected component, 2-SAT", "Tarjan, Kosaraju", $O(V + E)$, "12"),
  ("Random walk", "Markov chain", $O(V + E) "mỗi bước"$, "13"),
  ("Đẩy được tối đa bao nhiêu", "Dinic", $O(V^2 E)$, "14"),
  ("Bipartite matching", "Kuhn, Hopcroft-Karp", [$O(V E)$, $O(E sqrt(V))$], "15"),
  ("Coloring không xung đột", "DSATUR", "exponential (exact)", "16"),
  ("Clique, independent set, cover", "Bron-Kerbosch, König", "exponential / poly", "17"),
  ("Mọi node đúng một lần", "Bitmask DP", $O(2^V V^2)$, "18"),
  ("Tour rẻ nhất", "Held-Karp, 2-opt", $O(2^V V^2)$, "19"),
  ("Mọi edge đúng một lần", "Hierholzer", $O(E)$, "20"),
  ("Puzzle", "BFS trên state graph", "theo số state", "21"),
  cols: (38%, 28%, 22%, 12%),
)

= Breadth-First Search (BFS)

#let P = ((0, 1), (1, 0), (1, 2), (2.6, 0), (2.6, 2), (3.6, 1))
#let E6 = ((0, 1), (0, 2), (1, 2), (1, 3), (2, 4), (3, 4), (3, 5), (4, 5))

== Ý tưởng

BFS thăm node theo từng *lớp theo distance*: trước hết là start, sau đó mọi node cách start 1 edge, rồi mọi node cách 2 edge, và cứ thế. Hình dung như sóng nước lan ra từ một điểm. Công cụ giữ đúng thứ tự này là *queue* theo FIFO (first in, first out): node được phát hiện trước sẽ được xử lý trước.

== Vì sao BFS cho shortest path

Tại mọi thời điểm, queue chỉ chứa node thuộc hai lớp liên tiếp $d$ và $d+1$, trong đó node lớp $d$ đứng trước. Điều này đúng lúc đầu (chỉ có start ở lớp 0). Khi lấy một node lớp $d$ ra, mọi node mới được đẩy vào đều thuộc lớp $d+1$ và nằm ở cuối, nên tính chất được giữ. Do đó node được lấy ra theo thứ tự `dist` không giảm, và *lần đầu* chạm tới một node chính là qua path ít edge nhất.

Kết luận này chỉ đúng khi mọi edge có cost bằng nhau. Với weight khác nhau, đường nhiều edge hơn có thể rẻ hơn, khi đó cần Dijkstra.

== Flow và code

#flow[bfs(start)]
+ Đánh dấu `start` đã thấy, đặt `dist[start] = 0`, đẩy vào queue.
+ Nếu queue rỗng thì dừng.
+ Lấy node `u` ở đầu queue.
+ Với mỗi neighbor `v` của `u` chưa thấy: đánh dấu, ghi `last[v] = u` và `dist[v] = dist[u] + 1`, đẩy `v` vào cuối queue.
+ Quay lại bước 2.

```py
def bfs(graph, start):
    seen = {start}                  # Đánh dấu ngay khi push.
    dist = {start: 0}
    last = {start: None}            # Predecessor, dùng để dựng lại path.
    queue = deque([start])
    while queue:
        u = queue.popleft()         # FIFO: lấy ở đầu.
        for v in graph[u]:
            if v not in seen:
                seen.add(v)
                last[v] = u
                dist[v] = dist[u] + 1
                queue.append(v)     # Thêm ở cuối.
    return dist, last

def path_to(last, goal):
    if goal not in last:
        return None                 # Không tới được.
    path = []
    while goal is not None:
        path.append(goal)
        goal = last[goal]
    return path[::-1]               # Reverse lại thành start -> goal.
```

*Giải thích code.* `seen` trả lời câu hỏi "node này đã từng được đưa vào queue chưa". `last` tạo thành *BFS tree*: mỗi node trỏ về node đã phát hiện ra nó. Muốn biết path đến `goal`, ta đi ngược `last` về `start` rồi reverse thứ tự. Dùng `deque` vì `popleft` tốn $O(1)$, trong khi `list.pop(0)` phải dịch toàn bộ phần tử.

== Ví dụ từng bước

#let bf(u, st, d, es) = graph(P, E6, state: st, aux: d, es: es, below: (2, 4), unit: 1.08cm)
#let e1 = ("0-1": "t", "0-2": "t")
#let e2 = e1 + ("1-3": "t")
#let e3 = e2 + ("2-4": "t")
#let e4 = e3 + ("3-5": "t")
#figure(panels((1fr, 1fr, 1fr),
  ([Bước 1: xử lý node 0], bf(0, "cff...", ("0","1","1","","",""), e1)),
  ([Bước 2: xử lý node 1], bf(1, "dcff..", ("0","1","1","2","",""), e2)),
  ([Bước 3: xử lý node 2], bf(2, "ddcff.", ("0","1","1","2","2",""), e3)),
  ([Bước 4: xử lý node 3], bf(3, "dddcff", ("0","1","1","2","2","3"), e4)),
  ([Bước 5: xử lý node 4], bf(4, "ddddcf", ("0","1","1","2","2","3"), e4)),
  ([Bước 6: xử lý node 5], bf(5, "dddddc", ("0","1","1","2","2","3"), e4)),
), caption: [BFS từ node 0. Nhãn là `dist`, nét đậm tạo thành BFS tree.])

#tbl(("Bước", "pop", "push", "queue sau bước"),
  ("1", "0", "1, 2", "[1, 2]"), ("2", "1", "3", "[2, 3]"), ("3", "2", "4", "[3, 4]"),
  ("4", "3", "5", "[4, 5]"), ("5", "4", "không", "[5]"), ("6", "5", "không", "[]"),
)

Ở bước 3, node 2 nhìn thấy node 1 nhưng 1 đã được đánh dấu nên bị bỏ qua. Ở bước 5, node 4 nhìn thấy node 5 đã nằm trong queue nên cũng bỏ qua. Path đến node 5: `last[5] = 3`, `last[3] = 1`, `last[1] = 0`, reverse lại được $0 -> 1 -> 3 -> 5$ với 3 edge.

== Complexity và ứng dụng

Mỗi node vào và ra queue đúng một lần ($O(V)$), mỗi adjacency list được duyệt đúng một lần (tổng $O(E)$). Vậy time là $O(V + E)$, memory là $O(V)$. Ứng dụng: shortest path trên graph không weight, tìm đường trong maze, kiểm tra bipartite, bước dựng level của Dinic, giải puzzle.

*Multi-source BFS:* đẩy nhiều start vào queue ngay từ đầu với `dist = 0`. Kết quả là distance từ mỗi node đến source gần nhất, vẫn trong $O(V + E)$.

#note("Lỗi hay gặp")[Đánh dấu `seen` lúc pop thay vì lúc push. Khi đó một node có thể bị đẩy vào queue nhiều lần trước khi được pop, làm tốn thời gian và memory.]

== Bidirectional BFS

=== Ý tưởng

Khi đã biết cả `start` lẫn `goal`, ta chạy hai BFS cùng lúc: *forward search* từ `start` và *backward search* từ `goal`, dừng khi hai bên gặp nhau. BFS thường phải mở một vùng bán kính $d$. Hai BFS chỉ cần hai vùng bán kính khoảng $d slash 2$. Với branching factor $b$, số node giảm từ khoảng $b^d$ xuống $2 b^(d slash 2)$. Ví dụ $b = 10$, $d = 6$: từ khoảng $10^6$ xuống $2 dot 10^3$.

Ba quy tắc để kết quả đúng và nhanh:

- Mỗi lượt mở *trọn một level* của một phía, không mở lẻ từng node.
- Chọn phía có *frontier nhỏ hơn* để mở.
- Với directed graph, backward search phải đi trên *reverse graph*.

=== Vì sao đúng

Gọi $d_f$, $d_b$ là số level đã mở của hai phía. Khi chưa gặp nhau thì không có path nào dài không quá $d_f + d_b$. Mở thêm một level forward: nếu shortest path dài đúng $d_f + 1 + d_b$, node thứ $d_f + 1$ trên path đó nằm trong level mới và đã được backward thấy. Vậy lần gặp đầu tiên cho shortest path. Lập luận này dựa vào việc mỗi level được mở trọn vẹn. Nếu hai phía mở xen kẽ từng node và dừng ở node chung đầu tiên, path trả về có thể dài hơn shortest path.

=== Flow và code

#flow[bidirectional_bfs(start, goal)]
+ Nếu `start == goal`: trả về ngay.
+ Khởi tạo hai frontier và hai bảng `last`.
+ Chọn phía có frontier nhỏ hơn, mở trọn một level.
+ Node mới đã nằm trong `last` của phía kia: hai search gặp nhau, ghép path.
+ Một frontier rỗng mà chưa gặp: không có path.

```py
def bidirectional_bfs(graph, reverse, start, goal):
    if start == goal:
        return [start]
    last_f, last_b = {start: None}, {goal: None}
    front_f, front_b = [start], [goal]
    while front_f and front_b:
        forward = len(front_f) <= len(front_b)     # Mở phía nhỏ hơn.
        if forward:
            front, adj, last, other = front_f, graph, last_f, last_b
        else:
            front, adj, last, other = front_b, reverse, last_b, last_f
        nxt = []
        for u in front:                            # Trọn một level.
            for v in adj[u]:
                if v in last:
                    continue
                last[v] = u
                if v in other:                     # Hai phía gặp nhau.
                    return join_path(v, last_f, last_b)
                nxt.append(v)
        if forward:
            front_f = nxt
        else:
            front_b = nxt
    return None

def join_path(meet, last_f, last_b):
    path, u = [], meet
    while u is not None:                           # meet -> start.
        path.append(u)
        u = last_f[u]
    path.reverse()
    u = last_b[meet]
    while u is not None:                           # Sau meet -> goal.
        path.append(u)
        u = last_b[u]
    return path
```

*Giải thích code.* `last_b[v]` là node *kế tiếp* của `v` trên đường đến `goal`, nên nửa sau của path đi theo `last_b` mà không cần reverse. Với undirected graph, truyền `reverse = graph`.

=== Ví dụ từng bước

Tìm path từ node 0 đến node 9. Vàng là forward, xanh dương là backward, xanh lá là meeting node.

#let bg(st, es: (:)) = graph(((0, 1), (1.1, 0), (1.1, 1), (1.1, 2), (2.2, 0), (2.2, 2), (3.3, 1), (4.4, 0), (4.4, 2), (5.5, 1)),
  ((0,1), (0,2), (0,3), (1,4), (3,5), (4,6), (5,6), (6,7), (6,8), (7,9), (8,9)), state: st, es: es, unit: 1.08cm)
#figure(panels((1fr, 1fr),
  ([Khởi tạo], bg("1........2")),
  ([Level 1: forward mở 0], bg("1111.....2", es: ("0-1": "t", "0-2": "t", "0-3": "t"))),
  ([Level 2: backward mở 9], bg("1111...222", es: ("0-1": "t", "0-2": "t", "0-3": "t", "7-9": "t", "8-9": "t"))),
  ([Level 3: backward mở 7, 8], bg("1111..2222", es: ("0-1": "t", "0-2": "t", "0-3": "t", "7-9": "t", "8-9": "t", "6-7": "t"))),
), caption: [Backward được mở ở level 2 và 3 vì frontier của nó nhỏ hơn.])

Level 4 có hai frontier là `[1, 2, 3]` (3 node) và `[6]` (1 node), nên backward mở tiếp node 6 và được node 4, 5. Level 5 có forward `[1, 2, 3]` (3 node) và backward `[4, 5]` (2 node), nên backward mở tiếp: từ node 4 đi đến node 1, node này forward đã thấy.

#figure(bg("1311222222", es: ("0-1": "t", "1-4": "t", "4-6": "t", "6-7": "t", "7-9": "t")),
  caption: [Gặp nhau tại node 1. Path `0, 1, 4, 6, 7, 9` dài 5.])

#tbl(("Level", "Phía được mở", "Frontier mới", "Ghi chú"),
  ("1", "forward", "[1, 2, 3]", "hoà 1 và 1 thì chọn forward"),
  ("2", "backward", "[7, 8]", "1 < 3"),
  ("3", "backward", "[6]", "2 < 3"),
  ("4", "backward", "[4, 5]", "1 < 3"),
  ("5", "backward", "gặp tại 1", "2 < 3"),
)

=== Complexity và khi nào dùng

Worst case vẫn là $O(V + E)$ time và $O(V)$ memory. Lợi ích thực tế lớn khi graph rộng và branching factor cao: social network, word ladder, puzzle. Trên grid 2D lợi ích nhỏ hơn, vì hai hình tròn bán kính $d slash 2$ có tổng diện tích bằng một nửa hình tròn bán kính $d$.

#note("Điều kiện sử dụng")[Phải biết trước `goal` và đi ngược được từ `goal`. Nếu có nhiều goal, đưa tất cả vào `front_b` ngay từ đầu.]

= Depth-First Search (DFS)

== Ý tưởng

DFS đi sâu theo một branch đến khi không đi tiếp được, rồi mới *backtrack* về node gần nhất còn neighbor chưa thăm. Cơ chế nhớ đường về là *call stack* của recursion, hoặc một stack tường minh (LIFO).

Mỗi node có hai thời điểm quan trọng: *vào* (pre-order, lúc bắt đầu thăm) và *rời* (post-order, lúc mọi con cháu đã xong). Thứ tự này là nền tảng cho cycle detection, topological sort, bridge và SCC.

== Flow và code

#flow[dfs(u)]
+ Đánh dấu `u` đã thấy và ghi thời điểm vào.
+ Lần lượt xét từng neighbor `v`.
+ Nếu `v` chưa thấy: ghi `last[v] = u` và gọi `dfs(v)`. Việc xét neighbor tiếp theo của `u` chờ đến khi `dfs(v)` trả về.
+ Hết neighbor: ghi `u` vào `finished` rồi quay về parent.

```py
def dfs(u):
    seen.add(u)                  # Vào node (pre-order).
    for v in graph[u]:
        if v not in seen:
            last[v] = u          # Tree edge.
            dfs(v)
    finished.append(u)           # Rời node (post-order).

def dfs_iter(start):
    seen = {start}
    stack = [(start, iter(graph[start]))]
    while stack:
        u, it = stack[-1]        # Xem top của stack, chưa pop.
        v = next((x for x in it if x not in seen), None)
        if v is None:
            stack.pop()          # Hết neighbor: rời u.
            finished.append(u)
        else:
            seen.add(v)
            stack.append((v, iter(graph[v])))
```

*Giải thích code.* Bản iterative lưu trên stack cả node lẫn *iterator* của danh sách neighbor, để khi quay lại `u` ta tiếp tục đúng chỗ đang dở. Đây chính là thứ call stack làm giúp ta ở bản recursive. Cách viết đơn giản hơn (pop một node rồi push mọi neighbor) vẫn thăm đủ node nhưng không cho đúng thứ tự post-order. Python giới hạn depth recursion khoảng 1000, nên với graph sâu hãy dùng bản iterative.

== Ví dụ từng bước

#let df(st, d, es) = graph(P, E6, state: st, aux: d, es: es, below: (2, 4), unit: 1.08cm)
#let t1 = ("0-1": "t")
#let t2 = t1 + ("1-2": "t")
#let t3 = t2 + ("2-4": "t")
#let t4 = t3 + ("3-4": "t")
#let t5 = t4 + ("3-5": "t")
#figure(panels((1fr, 1fr, 1fr),
  ([Vào 0, stack \[0\]], df("c.....", ("0","","","","",""), (:))),
  ([Vào 1, stack \[0,1\]], df("fc....", ("0","1","","","",""), t1)),
  ([Vào 2, stack \[0,1,2\]], df("ffc...", ("0","1","2","","",""), t2)),
  ([Vào 4, stack \[0,1,2,4\]], df("fff.c.", ("0","1","2","","3",""), t3)),
  ([Vào 3, stack \[0,1,2,4,3\]], df("fffcf.", ("0","1","2","4","3",""), t4)),
  ([Vào 5, stack \[0,1,2,4,3,5\]], df("fffffc", ("0","1","2","4","3","5"), t5)),
), caption: [DFS từ node 0. Nhãn là thứ tự vào, nét đậm là tree edge.])

Sau khi vào node 5, không còn neighbor mới nên các node được rời theo thứ tự ngược: 5, 3, 4, 2, 1, 0. Đó chính là nội dung của `finished`.

== Edge classification

Trên *undirected graph*, mọi edge không thuộc DFS tree đều là *back edge*, tức nối một node với ancestor của nó. Lý do: nếu có edge `u-v` mà `u` được thăm trước, DFS không thể rời `u` khi `v` còn chưa thăm, nên `v` phải là descendant của `u`. Một back edge cộng với path trên tree tạo thành cycle.

#figure(graph(P, E6, es: t5 + ("0-2": "b", "1-3": "b", "4-5": "b"), unit: 1.4cm),
  caption: [Nét đậm: tree edge. Nét đứt: back edge, bằng chứng graph có cycle.])

Trên *directed graph* có bốn loại: tree edge, back edge (về ancestor), forward edge (xuống descendant đã thăm) và cross edge (sang branch khác đã xong). Directed graph có cycle khi và chỉ khi DFS gặp back edge. Để nhận ra, dùng ba trạng thái: chưa thăm, đang ở trên stack, đã rời. Chỉ edge trỏ vào node *đang ở trên stack* mới là back edge.

== Bài toán: WHITE, GRAY, BLACK coloring

*Đề bài (Find Eventual Safe States).* Cho directed graph. Node không có outgoing edge gọi là *terminal*. Một node là *safe* nếu mọi path xuất phát từ nó đều kết thúc ở terminal. Liệt kê mọi safe node theo thứ tự tăng dần.

*Nhận xét.* Một path không kết thúc chỉ khi nó đi vòng mãi trong một cycle. Vậy node *không* safe khi và chỉ khi từ nó tới được một cycle. Chạy brute force từ từng node sẽ lặp lại rất nhiều việc, còn DFS ba màu trả lời mọi node trong một lượt.

#tbl(("Màu", "Ý nghĩa trong DFS", "Kết luận cho bài này"),
  ("WHITE", "chưa thăm", "chưa biết"),
  ("GRAY", "đã vào, chưa rời (đang trên stack)", "đang xét, hoặc đã xác định là không safe"),
  ("BLACK", "đã rời, mọi neighbor đều BLACK", "safe"),
  cols: (16%, 42%, 42%),
)

Gặp edge đến node *GRAY* nghĩa là quay lại một node đang nằm trên path hiện tại (back edge), hoặc đi vào một node đã biết là không safe. Cả hai trường hợp đều kết luận không safe. Gặp node *BLACK* thì branch đó an toàn. Chỉ dùng hai trạng thái "đã thăm" và "chưa thăm" là không đủ, vì không phân biệt được cycle với một node đã xử lý xong từ branch khác.

#flow[dfs(u)]
+ Nếu `u` không còn WHITE: trả về `u` có phải BLACK không.
+ Tô `u` GRAY.
+ Duyệt từng neighbor. Một neighbor trả về false thì dừng ngay, *giữ nguyên* `u` màu GRAY.
+ Mọi neighbor đều safe: tô `u` BLACK.

```py
WHITE, GRAY, BLACK = 0, 1, 2

def eventual_safe_nodes(graph):
    color = [WHITE] * len(graph)

    def dfs(u):
        if color[u] != WHITE:
            return color[u] == BLACK    # GRAY: cycle hoặc không safe.
        color[u] = GRAY
        for v in graph[u]:
            if not dfs(v):
                return False            # u ở lại GRAY vĩnh viễn.
        color[u] = BLACK
        return True

    return [u for u in range(len(graph)) if dfs(u)]
```

*Ví dụ.* `graph = [[1,2], [2,3], [5], [0], [5], [], []]`. Trong hình: trắng là WHITE, xám là GRAY, đen là BLACK.

#let sf(st, es: (:)) = graph(((0, 0.7), (1.4, 0), (2.8, 0.7), (1.4, 1.5), (4.2, 1.6), (4.2, 0.7), (2.8, 1.8)),
  ((0,1), (0,2), (1,2), (1,3), (3,0), (2,5), (4,5)), state: st, es: es, directed: true, unit: 1.15cm)
#figure(panels((1fr, 1fr),
  ([Bước 1: vào 0, 1, 2], sf("GGGWWWW", es: ("0-1": "t", "1-2": "t"))),
  ([Bước 2: xong 5 rồi 2], sf("GGBWWBW", es: ("2-5": "t"))),
  ([Bước 3: edge 3-0 gặp GRAY], sf("GGBGWBW", es: ("0-1": "t", "1-3": "t", "3-0": "b"))),
  ([Bước 4: node 4 thành BLACK], sf("GGBGBBW", es: ("4-5": "t"))),
  ([Bước 5: node 6 là terminal], sf("GGBGBBB")),
), caption: [Cycle 0, 1, 3, 0 ở lại màu GRAY.])

#tbl(("Lời gọi", "Diễn biến", "Trả về"),
  ("dfs(0)", "0 thành GRAY, gọi dfs(1)", "false"),
  ("dfs(1)", "1 thành GRAY, gọi dfs(2) rồi dfs(3)", "false"),
  ("dfs(2)", "gọi dfs(5), 5 BLACK nên 2 BLACK", "true"),
  ("dfs(3)", "neighbor 0 đang GRAY", "false"),
  ("dfs(4)", "neighbor 5 BLACK", "true"),
  ("dfs(6)", "không có neighbor", "true"),
)

Đáp án là `[2, 4, 5, 6]`. Mỗi node chuyển khỏi WHITE đúng một lần và mỗi edge được xét nhiều nhất một lần, nên time là $O(V + E)$, memory $O(V)$.

*Cách khác.* Reverse mọi edge rồi chạy Kahn bắt đầu từ các terminal. Node nào được lấy ra là safe. Cách này không dùng recursion.

#note("Lỗi hay gặp")[Khi phát hiện cycle lại tô node về WHITE (như backtracking). Node đó sẽ bị duyệt lại nhiều lần và complexity có thể thành exponential. Cùng khuôn ba màu này giải được: phát hiện cycle trong Course Schedule, deadlock detection, và topological sort.]

== So sánh BFS và DFS

#tbl(("", "BFS", "DFS"),
  ("Cấu trúc", "queue", "stack, recursion"),
  ("Thứ tự", "theo lớp", "theo branch"),
  ("Time", $O(V + E)$, $O(V + E)$),
  ("Memory", [theo width, tối đa $O(V)$], [theo depth, tối đa $O(V)$]),
  ("Mạnh ở", "shortest path không weight", "cấu trúc: cycle, order, component"),
  ("Rủi ro", "tốn memory khi graph rộng", "stack overflow khi graph sâu"),
)

= Connected components

== Ý tưởng

*Connected component* là nhóm node lớn nhất (maximal) trong undirected graph mà từ node nào cũng tới được mọi node khác trong nhóm. Quan hệ "tới được nhau" có tính phản xạ, đối xứng và bắc cầu, tức là một *equivalence relation*. Vì vậy các component chia tập node thành những phần rời nhau, mỗi node thuộc đúng một component.

== Flow và code

#flow[components()]
+ Đặt `id = 0`.
+ Quét lần lượt mọi node `s`.
+ Nếu `s` chưa có component: chạy BFS hoặc DFS từ `s`, gán `id` cho mọi node tới được.
+ Tăng `id` và tiếp tục quét.

```py
def components(graph, n):
    comp = [-1] * n                # -1 nghĩa là chưa thăm.
    cid = 0
    for s in range(n):
        if comp[s] != -1:
            continue               # Đã thuộc một component.
        comp[s] = cid
        stack = [s]
        while stack:
            u = stack.pop()
            for v in graph[u]:
                if comp[v] == -1:
                    comp[v] = cid
                    stack.append(v)
        cid += 1
    return cid, comp
```

*Giải thích code.* Array `comp` vừa đóng vai trò `seen` vừa lưu kết quả. Vòng lặp ngoài không làm complexity tăng lên, vì mỗi node chỉ được đưa vào stack một lần trong cả chương trình. Tổng vẫn là $O(V + E)$. Sau đó câu hỏi "`u` và `v` có nối với nhau không" trả lời trong $O(1)$ bằng `comp[u] == comp[v]`.

== Ví dụ

#let Q = ((0, 0.2), (0.3, 1.5), (1.2, 0), (1.5, 1.4), (2.4, 0.1), (3, 1.1))
#let QE = ((0, 2), (2, 4), (1, 3))
#figure(panels((1fr, 1fr, 1fr),
  ([Ban đầu], graph(Q, QE)),
  ([DFS từ 0: component 0], graph(Q, QE, state: "1.1.1.", es: ("0-2": "t", "2-4": "t"))),
  ([Từ 1 và 5: component 1, 2], graph(Q, QE, state: "121213", es: ("0-2": "t", "2-4": "t", "1-3": "t"))),
), caption: [Mỗi màu highlight là một component.])

#note("Mở rộng")[Nếu edge được thêm dần theo thời gian, dùng *Union-Find* (chương MST) thay vì chạy lại DFS. Với directed graph cần khái niệm khác là strongly connected component.]

= Dijkstra

#let P = ((0, 1), (1.2, 0), (1.2, 2), (2.7, 0), (2.7, 2), (3.9, 1))
#let E = ((0,1,"7"), (0,2,"2"), (2,1,"3"), (1,3,"2"), (2,4,"8"), (4,3,"1"), (3,5,"6"), (4,5,"2"))

== Ý tưởng và lý do đúng

Dijkstra tìm shortest path từ một *source* đến mọi node khi *mọi weight không âm*. Mỗi node có một giá trị `dist`: cost rẻ nhất *đã biết* từ source. Ban đầu chỉ có source bằng 0, còn lại là infinity. `dist` chỉ có giảm.

Thao tác cơ bản là *relaxation*: với edge `u -> v` có weight `w`, nếu `dist[u] + w < dist[v]` thì đi qua `u` rẻ hơn, ta cập nhật `dist[v]`.

Ý tưởng *greedy*: trong các node chưa chốt, node `u` có `dist` nhỏ nhất đã đạt giá trị optimal. Chứng minh: giả sử có path khác đến `u` rẻ hơn. Path đó phải rời tập đã chốt tại một node chưa chốt `x`. Cost đến `x` đã không nhỏ hơn `dist[u]` (vì `u` là nhỏ nhất), và phần còn lại từ `x` đến `u` có cost không âm. Vậy tổng không thể nhỏ hơn `dist[u]`, mâu thuẫn.

Dijkstra có thể xem là BFS tổng quát hoá: queue FIFO được thay bằng *priority queue* (min-heap) sắp theo `dist`.

== Flow và code

#flow[dijkstra(s)]
+ Đặt `dist[s] = 0`, mọi node khác là `INF`. Đẩy `(0, s)` vào heap.
+ Pop entry `(d, u)` nhỏ nhất.
+ Nếu `d > dist[u]`: đây là entry cũ (stale), bỏ qua.
+ Relax mọi edge đi ra từ `u`. Mỗi lần `dist[v]` giảm, ghi `last[v] = u` và push `(dist[v], v)`.
+ Lặp đến khi heap rỗng.

```py
def dijkstra(graph, s):
    dist = [INF] * len(graph)
    last = [None] * len(graph)
    dist[s] = 0
    heap = [(0, s)]
    while heap:
        d, u = heappop(heap)          # Node có dist nhỏ nhất.
        if d > dist[u]:
            continue                  # Stale entry (lazy deletion).
        for v, w in graph[u]:
            if d + w < dist[v]:       # Relax.
                dist[v] = d + w
                last[v] = u
                heappush(heap, (dist[v], v))
    return dist, last
```

*Giải thích code.* Heap chuẩn không hỗ trợ giảm key của một phần tử đang nằm trong nó. Thay vì vậy ta push thêm một entry mới rẻ hơn, còn entry cũ để lại. Khi entry cũ được pop, điều kiện `d > dist[u]` loại nó. Kỹ thuật này gọi là *lazy deletion*. Heap chứa tối đa $E + 1$ entry.

== Ví dụ từng bước

#let dj(st, d, es) = graph(P, E, state: st, aux: d, es: es, below: (2, 4), directed: true, unit: 1.3cm)
#let a = ("0-1": "t", "0-2": "t")
#let b = ("0-2": "t", "2-1": "t", "2-4": "t")
#let c = b + ("1-3": "t")
#let d = c + ("3-5": "t")
#let e = c + ("4-5": "t")
#figure(panels((1fr, 1fr),
  ([Chốt node 0 (dist = 0)], dj("cff...", ("0","7","2","∞","∞","∞"), a)),
  ([Chốt node 2 (dist = 2)], dj("dfc.f.", ("0","5","2","∞","10","∞"), b)),
  ([Chốt node 1 (dist = 5)], dj("dcdff.", ("0","5","2","7","10","∞"), c)),
  ([Chốt node 3 (dist = 7)], dj("dddcff", ("0","5","2","7","10","13"), d)),
  ([Chốt node 4 (dist = 10)], dj("ddddcf", ("0","5","2","7","10","12"), e)),
  ([Chốt node 5 (dist = 12)], dj("dddddc", ("0","5","2","7","10","12"), e)),
), caption: [Dijkstra từ node 0. Nét đậm là `last` hiện tại của mỗi node.])

#tbl(("Chốt", "d0", "d1", "d2", "d3", "d4", "d5"),
  ("0", [*0*], "7", "2", "∞", "∞", "∞"),
  ("2", "0", "5", [*2*], "∞", "10", "∞"),
  ("1", "0", [*5*], "2", "7", "10", "∞"),
  ("3", "0", "5", "2", [*7*], "10", "13"),
  ("4", "0", "5", "2", "7", [*10*], "12"),
  ("5", "0", "5", "2", "7", "10", [*12*]),
)

Ô in đậm là node vừa chốt. Ở bước chốt node 2, `dist[1]` giảm từ 7 xuống 5: heap lúc này có cả entry `(7, 1)` và `(5, 1)`, entry `(7, 1)` sẽ bị bỏ qua khi được pop. Ở bước chốt node 4, edge `4 -> 3` cho $10 + 1 = 11 > 7$ nên không đổi.

Dựng lại path: `last[5] = 4`, `last[4] = 2`, `last[2] = 0`. Shortest path là $0 -> 2 -> 4 -> 5$ với cost 12.

== Complexity

Có tối đa $E$ lần push và pop, mỗi lần $O(log E) = O(log V)$. Cộng thêm $V$ node, tổng là $O((V + E) log V)$ với binary heap. Với dense graph, bản dùng array (tìm min bằng vòng lặp) đạt $O(V^2)$ và có thể nhanh hơn.

#note("Vì sao không dùng weight âm")[Chứng minh ở trên cần phần còn lại của path có cost không âm. Ví dụ: `0 -> 1` cost 2, `0 -> 2` cost 3, `2 -> 1` cost $-2$. Dijkstra chốt node 1 với `dist = 2` trước, trong khi đường $0 -> 2 -> 1$ chỉ tốn 1. Các node phía sau node 1 đã được tính theo giá trị sai.]

== Bidirectional Dijkstra

=== Ý tưởng

Chạy Dijkstra từ `s` trên graph và từ `t` trên reverse graph. Mỗi phía có `dist` và heap riêng. Trong lúc chạy, ta giữ $mu$ là cost của path `s` đến `t` *tốt nhất đã thấy*. Mỗi khi xét edge dẫn đến node `v` mà phía kia đã có `dist`, cập nhật $mu$ bằng `dist_f[v] + dist_b[v]`.

=== Điều kiện dừng

Gọi $"top"_f$ và $"top"_b$ là key nhỏ nhất trong hai heap. Dừng khi:

#align(center)[$"top"_f + "top"_b >= mu$]

*Lý do đúng.* Giả sử còn path $P$ có cost $L < "top"_f + "top"_b$. Khi đó trên $P$ có một edge $(x, y)$ mà `x` đã được forward chốt và `y` đã được backward chốt. Edge này đã được xét lúc chốt đầu chốt sau, nên $mu <= L$. Vậy khi điều kiện dừng đúng, không còn path nào rẻ hơn $mu$.

=== Flow và code

#flow[bidirectional_dijkstra(s, t)]
+ Khởi tạo hai phía, $mu$ là infinity.
+ Nếu tổng hai top không nhỏ hơn $mu$: dừng.
+ Pop từ phía có top nhỏ hơn, bỏ qua stale entry.
+ Relax các edge. Với mỗi node đến được, thử cập nhật $mu$ và `meet`.
+ Ghép path tại `meet` bằng `join_path`.

```py
def bidirectional_dijkstra(graph, reverse, s, t):
    adj = (graph, reverse)                   # 0: forward, 1: backward.
    dist = ({s: 0}, {t: 0})
    last = ({s: None}, {t: None})
    heap = ([(0, s)], [(0, t)])
    best, meet = (0, s) if s == t else (INF, None)

    while heap[0] and heap[1]:
        if heap[0][0][0] + heap[1][0][0] >= best:
            break                            # Không thể rẻ hơn nữa.
        side = 0 if heap[0][0][0] <= heap[1][0][0] else 1
        d, u = heappop(heap[side])
        if d > dist[side][u]:
            continue                         # Stale entry.
        for v, w in adj[side][u]:
            if d + w < dist[side].get(v, INF):
                dist[side][v] = d + w
                last[side][v] = u
                heappush(heap[side], (d + w, v))
            total = dist[side][v] + dist[1 - side].get(v, INF)
            if total < best:                 # Path tốt hơn qua v.
                best, meet = total, v

    if meet is None:
        return INF, None
    return best, join_path(meet, last[0], last[1])
```

*Giải thích code.* `side` cho phép một đoạn code phục vụ cả hai phía. `reverse[v]` chứa cặp `(u, w)` với mỗi edge `u -> v`. $mu$ được cập nhật ngay khi relax, không đợi node được chốt.

=== Ví dụ: vì sao không được dừng ở node chung đầu tiên

#let bd(st, es: (:)) = graph(((0, 1), (1.3, 0), (2.9, 0), (4.2, 1), (2.1, 1.8)),
  ((0,1,"4"), (1,2,"3"), (2,3,"4"), (0,4,"6"), (4,3,"6")), names: ("s", "u", "v", "t", "x"), state: st, es: es, unit: 1.25cm)
#figure(panels((1fr, 1fr),
  ([Chốt s, t, u, v], bd("1122.")),
  ([Cách sai: dừng tại x, 6 + 6 = 12], bd("11223", es: ("0-4": "b", "4-3": "b"))),
), caption: [Undirected graph. Path qua `x` cost 12, path `s, u, v, t` cost 11.])

#tbl(("Bước", "Chốt", [$"top"_f$], [$"top"_b$], [$mu$ sau bước]),
  ("1", "forward s (0)", "4", "0", "∞"),
  ("2", "backward t (0)", "4", "4", "12 (qua x)"),
  ("3", "forward u (4)", "6", "4", "11 (qua v)"),
  ("4", "backward v (4)", "6", "6", "11"),
  ("5", "dừng", "6", "6", "11 (vì 6 + 6 >= 11)"),
)

Ở bước 2, `x` đã có `dist` từ cả hai phía nên $mu = 6 + 6 = 12$. Ở bước 3, forward xét edge `u-v` và thấy backward đã có `dist[v] = 4`, nên $mu$ giảm còn $4 + 3 + 4 = 11$. Một cách làm sai là chạy đến khi có node được cả hai phía chốt rồi trả về tổng `dist` của node đó: node ấy là `x`, cho đáp án 12.

=== Complexity và mở rộng

Worst case $O((V + E) log V)$, bằng Dijkstra thường. Trên road network, số node phải chốt thường giảm khoảng một nửa. Weight vẫn phải không âm. Kết hợp với heuristic được *bidirectional A\**, nhưng điều kiện dừng khác và cần heuristic consistent cho cả hai phía. Road routing dùng trong thực tế, ví dụ *Contraction Hierarchies*, cũng xây trên bidirectional Dijkstra.

#note("Lỗi hay gặp")[Dừng ở node chung đầu tiên. Quên dùng reverse graph cho directed graph. Trả về `dist_f[meet] + dist_b[meet]` của node vừa pop thay vì $mu$.]

= Bellman-Ford

#let P = ((0, 1), (1.6, 0), (1.6, 2), (3.4, 1))
#let E = ((2,3,"2"), (1,2,"-3"), (0,1,"4"), (0,2,"3"))

== Ý tưởng và lý do đúng

Bellman-Ford không chốt node nào sớm. Nó relax *mọi edge*, lặp lại nhiều vòng, nên chấp nhận được weight âm.

Invariant: sau vòng thứ $k$, `dist[v]` không lớn hơn cost của path rẻ nhất từ source đến `v` dùng tối đa $k$ edge. Chứng minh bằng induction: path tốt nhất dùng $k$ edge gồm một path tốt nhất $k-1$ edge đến `u` cộng edge `u -> v`, và vòng thứ $k$ có relax edge đó.

Path đơn có nhiều nhất $V - 1$ edge, nên sau $V - 1$ vòng mọi `dist` đã đúng. Nếu vòng thứ $V$ vẫn còn thay đổi thì tồn tại path dài hơn $V - 1$ edge mà lại rẻ hơn, tức là path đó đi qua một *negative cycle*. Khi đó shortest path đến các node liên quan không tồn tại, vì cứ đi thêm một vòng là rẻ thêm.

== Flow và code

#flow[bellman_ford(s)]
+ Đặt `dist[s] = 0`, còn lại `INF`.
+ Mỗi vòng, duyệt toàn bộ edge và relax.
+ Nếu cả vòng không có gì đổi: đã hội tụ, trả kết quả.
+ Nếu chạy đến vòng $V$ mà vẫn đổi: báo negative cycle.

```py
def bellman_ford(n, edges, s):
    dist = [INF] * n
    last = [None] * n
    dist[s] = 0
    for round in range(1, n + 1):
        changed = False
        for u, v, w in edges:
            if dist[u] != INF and dist[u] + w < dist[v]:
                dist[v] = dist[u] + w
                last[v] = u
                changed = True
        if not changed:
            return dist, last      # Hội tụ sớm.
    return NEGATIVE_CYCLE          # Vòng n vẫn còn thay đổi.
```

*Giải thích code.* Điều kiện `dist[u] != INF` ngăn việc tính `INF + w` với `w` âm, điều này quan trọng khi `INF` là một số nguyên lớn. Code chỉ phát hiện negative cycle *tới được từ* `s`. Muốn tìm mọi negative cycle, khởi tạo mọi `dist` bằng 0 (tương đương thêm một super source).

== Ví dụ từng bước

Kết quả từng vòng phụ thuộc thứ tự duyệt edge. Ví dụ này duyệt theo thứ tự `2->3`, `1->2`, `0->1`, `0->2` (ngược chiều path, để thấy rõ từng vòng).

#let bfg(d, es) = graph(P, E, aux: d, es: es, below: (2,), directed: true, unit: 1.3cm)
#figure(panels((1fr, 1fr),
  ([Khởi tạo], bfg(("0","∞","∞","∞"), (:))),
  ([Vòng 1], bfg(("0","4","3","∞"), ("0-1": "t", "0-2": "t"))),
  ([Vòng 2], bfg(("0","4","1","5"), ("1-2": "t", "2-3": "t"))),
  ([Vòng 3], bfg(("0","4","1","3"), ("2-3": "t"))),
), caption: [Nét đậm là các edge vừa relax thành công trong vòng đó.])

#tbl(("Vòng", "d0", "d1", "d2", "d3", "Ghi chú"),
  ("1", "0", "4", "3", "∞", [`0->1`, `0->2`]),
  ("2", "0", "4", "1", "5", [`2->3` cho 5, rồi `1->2` giảm d2 còn 1]),
  ("3", "0", "4", "1", "3", [`2->3` dùng d2 mới]),
  ("4", "0", "4", "1", "3", "không đổi, dừng"),
)

== Negative cycle

#figure(graph(((0, 1), (1.6, 0), (3.2, 1)), ((0,1,"1"), (1,2,"-4"), (2,0,"2")), directed: true, unit: 1.4cm, es: ("0-1": "t", "1-2": "t", "2-0": "t")),
  caption: [Tổng weight $1 - 4 + 2 = -1$. Mỗi vòng đi lại rẻ thêm 1.])

Để liệt kê cycle: lấy một node vừa được relax ở vòng $V$, đi ngược `last` đúng $V$ bước để chắc chắn đứng trên cycle, rồi đi tiếp đến khi gặp lại node đó.

#note("Complexity")[Tối đa $V$ vòng, mỗi vòng $E$ edge: $O(V E)$ time, $O(V)$ memory. Biến thể *SPFA* chỉ xét lại các node có `dist` vừa đổi, thường nhanh hơn nhưng worst case vẫn là $O(V E)$.]

= Floyd-Warshall và graph diameter

#let P = ((0, 0), (1.8, 0), (1.8, 1.6), (0, 1.6))
#let E = ((0,1,"3"), (0,2,"8"), (1,2,"2"), (2,3,"1"), (3,0,"6"))

== Ý tưởng

Floyd-Warshall tính shortest path cho *mọi cặp* node bằng *dynamic programming*. Đặt `d[k][i][j]` là cost rẻ nhất từ `i` đến `j` khi node trung gian chỉ được lấy trong tập ${0, dots, k}$. Khi cho phép thêm node `k`, path tốt nhất chỉ có hai khả năng:

- Không đi qua `k`: giữ nguyên `d[k-1][i][j]`.
- Đi qua `k` đúng một lần: ghép `i -> k` và `k -> j`, mỗi nửa chỉ dùng node trung gian nhỏ hơn `k`.

Vì hàng `k` và cột `k` không đổi trong lượt `k` (khi không có negative cycle, do `d[k][k] = 0`), ta cập nhật tại chỗ trên một matrix 2D, không cần giữ chiều `k`.

== Flow và code

#flow[floyd_warshall()]
+ Khởi tạo `d` từ adjacency matrix: 0 trên đường chéo, `INF` nếu không có edge.
+ Với mỗi `k`, thử đi vòng qua `k` cho mọi cặp `(i, j)`.
+ Nếu có `d[i][i] < 0` thì graph có negative cycle.

```py
def floyd_warshall(d):
    n = len(d)
    for k in range(n):            # k BẮT BUỘC ở vòng ngoài cùng.
        for i in range(n):
            for j in range(n):
                if d[i][k] + d[k][j] < d[i][j]:
                    d[i][j] = d[i][k] + d[k][j]
                    nxt[i][j] = nxt[i][k]    # Để dựng lại path.
    if any(d[i][i] < 0 for i in range(n)):
        return NEGATIVE_CYCLE
    return d

def diameter(d):
    return max(max(row) for row in d)
```

*Giải thích code.* `nxt[i][j]` là node kế tiếp trên đường từ `i` đến `j`, khởi tạo bằng `j` cho mỗi edge. Nếu đặt `k` ở vòng trong, một cặp `(i, j)` sẽ được tính xong trước khi các đoạn `i -> k`, `k -> j` đạt optimal, và kết quả sai. Khi `INF` là số nguyên và có weight âm, phải kiểm tra `d[i][k]` và `d[k][j]` khác `INF` trước khi cộng.

== Ví dụ từng bước

#figure(graph(P, E, directed: true, unit: 1.5cm), caption: [Input graph.])

#let fmat(title, ..rows) = block(breakable: false, stack(spacing: 4pt,
  text(size: 9.5pt, style: "italic", title),
  table(columns: 5, inset: 4pt, align: center,
    [], [*0*], [*1*], [*2*], [*3*],
    ..rows.pos().enumerate().map(((i, r)) => ([*#i*], ..r.map(c => [#c]))).flatten())))
#align(center, grid(columns: 2, column-gutter: 20pt, row-gutter: 12pt,
  fmat([Ban đầu], ("0","3","8","∞"), ("∞","0","2","∞"), ("∞","∞","0","1"), ("6","∞","∞","0")),
  fmat([Sau k = 0], ("0","3","8","∞"), ("∞","0","2","∞"), ("∞","∞","0","1"), ("6",[*9*],[*14*],"0")),
  fmat([Sau k = 1], ("0","3",[*5*],"∞"), ("∞","0","2","∞"), ("∞","∞","0","1"), ("6","9",[*11*],"0")),
  fmat([Sau k = 2], ("0","3","5",[*6*]), ("∞","0","2",[*3*]), ("∞","∞","0","1"), ("6","9","11","0")),
  fmat([Sau k = 3], ("0","3","5","6"), ([*9*],"0","2","3"), ([*7*],[*10*],"0","1"), ("6","9","11","0")),
))

Ô in đậm là ô vừa đổi. Ví dụ tại `k = 0`: từ 3 đến 1 đi qua 0 tốn $6 + 3 = 9$. Tại `k = 3`: từ 2 đến 1 là $d[2][3] + d[3][1] = 1 + 9 = 10$.

== Graph diameter

*Eccentricity* của một node là distance shortest path lớn nhất từ nó đến node khác. *Diameter* là eccentricity lớn nhất, *radius* là nhỏ nhất. Ở ví dụ này diameter là 11 (từ 3 đến 2). Nếu matrix cuối còn ô ∞ thì graph không strongly connected và diameter được coi là vô hạn.

#note("Complexity")[$O(V^3)$ time, $O(V^2)$ memory. Với sparse graph không có weight âm, chạy Dijkstra từ từng node ($O(V (V + E) log V)$) thường nhanh hơn. Thay `min` và `+` bằng `or` và `and` ta được *transitive closure* (Warshall).]

= Heuristic search: Greedy best-first và A\*

== Ý tưởng

Dijkstra lan đều mọi hướng, kể cả hướng đi xa khỏi đích. Khi chỉ cần đường đến *một goal*, ta có thể dùng thêm thông tin: *heuristic* $h(n)$ ước lượng cost còn lại từ `n` đến goal.

- $g(n)$: cost thật đã đi từ start đến `n`.
- *Dijkstra* ưu tiên $g$ nhỏ nhất.
- *Greedy best-first* ưu tiên $h$ nhỏ nhất: chỉ nhìn phía trước, nhanh nhưng không đảm bảo optimality.
- *A\** ưu tiên $f(n) = g(n) + h(n)$: ước lượng cost của cả path đi qua `n`.

== Admissible và consistent

Heuristic là *admissible* nếu không bao giờ ước lượng quá cost thật: $h(n) <= h^*(n)$. Khi đó A\* optimal. Lý do: giả sử A\* sắp trả về goal với cost lớn hơn optimal $C^*$. Trên path optimal luôn còn một node `n` đang chờ trong heap với $g$ đúng, nên $f(n) = g(n) + h(n) <= C^*$. Node đó phải được pop trước goal, mâu thuẫn.

Heuristic là *consistent* nếu $h(u) <= w(u, v) + h(v)$ với mọi edge. Tính chất này mạnh hơn admissible (khi $h("goal") = 0$) và đảm bảo mỗi node chỉ cần mở một lần. A\* với heuristic consistent chính là Dijkstra trên weight đã điều chỉnh $w'(u,v) = w(u,v) - h(u) + h(v) >= 0$.

== Flow và code

#flow[a_star(start, goal)]
+ Đẩy start vào heap với key $h("start")$.
+ Pop node có key nhỏ nhất. Bỏ qua nếu entry đã cũ.
+ Nếu là goal: dựng path từ `last` và dừng.
+ Relax các neighbor, push với key $g(v) + h(v)$.

```py
def a_star(start, goal, h):
    g = {start: 0}
    last = {start: None}
    heap = [(h(start), h(start), start)]     # (f, h, node)
    while heap:
        f, _, u = heappop(heap)              # Hoà f thì h nhỏ hơn ra trước.
        if f > g[u] + h(u):
            continue                         # Stale entry.
        if u == goal:
            return path_to(last, goal)
        for v, w in neighbors(u):
            if g[u] + w < g.get(v, INF):
                g[v] = g[u] + w
                last[v] = u
                heappush(heap, (g[v] + h(v), h(v), v))
    return None

def greedy(start, goal, h):
    last = {start: None}
    heap = [(h(start), start)]
    while heap:
        _, u = heappop(heap)
        if u == goal:
            return path_to(last, goal)
        for v, w in neighbors(u):
            if v not in last:                # Không xét lại node.
                last[v] = u
                heappush(heap, (h(v), v))    # Chỉ dùng h.
    return None
```

*Giải thích code.* Chỉ cần sửa key của heap là đổi giữa ba algorithm: $g$ cho Dijkstra, $h$ cho Greedy, $g + h$ cho A\*. Goal được kiểm tra lúc *pop*, không phải lúc push: lần push đầu tiên đến goal chưa chắc là rẻ nhất.

== So sánh trên grid có tường

Cả ba algorithm chạy trên cùng một map, đi 4 hướng, mỗi bước cost 1, heuristic Manhattan $abs(x - x_g) + abs(y - y_g)$. Khi hoà $f$, A\* chọn $h$ nhỏ hơn.

#let gridmap(rows) = {
  let s = 0.41cm
  grid(columns: (s,) * rows.at(0).len(), rows: s,
    ..rows.join("").clusters().map(c => rect(width: s, height: s, inset: 0pt, stroke: 0.4pt + luma(150),
      fill: if c == "#" { black } else if c == "v" { palette.f } else if c == "p" { palette.c } else if c in ("S", "G") { palette.c } else { white },
      align(center + horizon, text(size: 7pt, weight: "bold", if c in ("S", "G") { c } else if c == "p" { "•" } else { "" })))))
}
#figure(panels((1fr, 1fr, 1fr),
  ([Dijkstra: mở 68 ô, path 17 bước], gridmap(("vppppppppppv", "vpv#####vvpv", "vpvvvvv#vvpv", "vpvvvvv#vvpv", "vSvvvvv#vvGv", "vvvvvvv#v...", "vvvvvvv#....", "vv######...."))),
  ([Greedy: mở 47 ô, path 25 bước], gridmap(("..ppppppppp.", "..p#####..p.", ".vppppp#..p.", "vvvvvvp#..p.", "vSppppp#..G.", "vvvvvvv#....", ".vvvvvv#....", "..######...."))),
  ([A\*: mở 51 ô, path 17 bước], gridmap(("..ppppppppp.", ".vp#####..p.", "vvpvvvv#..p.", "vvpvvvv#..p.", "vSpvvvv#..G.", "vvvvvvv#....", "vvvvvvv#....", ".v######...."))),
), caption: [S: start, G: goal, ô đen: tường, ô vàng nhạt: đã mở, ô đánh dấu chấm: path.])

Greedy lao thẳng về phía goal, chui vào cái bẫy hình chữ U rồi phải vòng ra, nên path dài hơn 8 bước. Dijkstra tìm đúng 17 bước nhưng mở nhiều ô nhất. A\* giữ được optimality với ít ô hơn.

== Chọn heuristic

#tbl(("Heuristic", "Ảnh hưởng"),
  ($h = 0$, "A* trở thành Dijkstra"),
  ([$h <= h^*$], "optimal, h càng sát thì càng ít node phải mở"),
  ([$h = h^*$], "gần như chỉ đi trên path optimal (khi phá hoà tốt)"),
  ([$h > h^*$], "thường nhanh hơn nhưng có thể cho path không optimal"),
)

Ví dụ: Manhattan cho grid 4 hướng, Chebyshev cho grid 8 hướng (chéo cost 1), Euclidean cho map. Cách tạo heuristic tổng quát là *bỏ bớt ràng buộc* của bài toán: solution của bài toán nới lỏng không bao giờ đắt hơn bài toán gốc. Lấy `max` của nhiều heuristic admissible vẫn được heuristic admissible. *Weighted A\** dùng $g + epsilon h$ ($epsilon > 1$), đổi optimality lấy tốc độ, cost không vượt quá $epsilon$ lần cost optimal.

= Topological sort

== Ý tưởng

Topological order là cách xếp node của *DAG* sao cho mọi edge `u -> v` có `u` đứng trước `v`. Edge mang nghĩa dependency: môn tiên quyết, thứ tự build, công thức trong spreadsheet. Thứ tự tồn tại khi và chỉ khi graph không có cycle: DAG hữu hạn luôn có ít nhất một node in-degree 0, gỡ nó đi vẫn còn DAG, còn cycle thì không node nào trên đó đứng đầu được. Thường có nhiều thứ tự hợp lệ.

== Cách 1: Kahn

#flow[kahn()]
+ Tính in-degree của mọi node.
+ Đưa mọi node in-degree 0 vào queue `ready`.
+ Lấy một node, thêm vào `order`.
+ Xoá các edge đi ra của nó: giảm in-degree của neighbor, node nào về 0 thì vào `ready`.
+ Kết thúc: nếu `order` thiếu node thì có cycle.

```py
def kahn(graph, n):
    indeg = [0] * n
    for u in range(n):
        for v in graph[u]:
            indeg[v] += 1
    ready = deque(u for u in range(n) if indeg[u] == 0)
    order = []
    while ready:
        u = ready.popleft()
        order.append(u)
        for v in graph[u]:
            indeg[v] -= 1            # Xoá edge u -> v.
            if indeg[v] == 0:
                ready.append(v)      # Hết dependency.
    if len(order) < n:
        return CYCLE
    return order
```

#let P = ((0, 0), (0, 1.4), (1.3, 0), (1.3, 1.4), (2.4, 0.7), (3.5, 0.7))
#let E = ((0,2), (1,3), (2,4), (3,4), (4,5))
#let kg(st, d, es) = graph(P, E, state: st, aux: d, es: es, below: (1, 3), directed: true, unit: 1.08cm)
#let x1 = ("0-2": "x")
#let x2 = x1 + ("1-3": "x")
#let x3 = x2 + ("2-4": "x")
#let x4 = x3 + ("3-4": "x")
#let x5 = x4 + ("4-5": "x")
#figure(panels((1fr, 1fr, 1fr),
  ([Lấy 0, order \[0\]], kg("cff...", ("0","0","0","1","2","1"), x1)),
  ([Lấy 1, order \[0,1\]], kg("dcff..", ("0","0","0","0","2","1"), x2)),
  ([Lấy 2, order \[0,1,2\]], kg("ddcf..", ("0","0","0","0","1","1"), x3)),
  ([Lấy 3, order \[0,1,2,3\]], kg("dddcf.", ("0","0","0","0","0","1"), x4)),
  ([Lấy 4, order \[0,...,4\]], kg("ddddcf", ("0","0","0","0","0","0"), x5)),
  ([Lấy 5, order \[0,...,5\]], kg("dddddc", ("0","0","0","0","0","0"), x5)),
), caption: [Kahn. Nhãn là in-degree còn lại, edge nét chấm là đã xoá.])

== Cách 2: DFS post-order

Một node được rời (post-order) chỉ sau khi mọi node phụ thuộc vào nó (descendant) đã rời. Vì vậy đảo ngược thứ tự `finished` cho ta topological order. Ba trạng thái giúp phát hiện cycle.

```py
def topo_dfs(graph, n):
    state = [0] * n              # 0: chưa thăm, 1: trên stack, 2: xong.
    finished = []
    def visit(u):
        state[u] = 1
        for v in graph[u]:
            if state[v] == 1:
                raise CycleError # Back edge.
            if state[v] == 0:
                visit(v)
        state[u] = 2
        finished.append(u)
    for u in range(n):
        if state[u] == 0:
            visit(u)
    return finished[::-1]
```

Trên ví dụ trên, `finished` là `[5, 4, 2, 0, 3, 1]`, đảo lại thành `[1, 3, 0, 2, 4, 5]`: khác kết quả Kahn nhưng vẫn hợp lệ.

#note("Ứng dụng tiếp theo")[Cả hai cách đều $O(V + E)$. Sau khi có topological order, shortest path và *longest path* trên DAG tính được bằng một lượt relax theo thứ tự đó, kể cả weight âm. Đây là cơ sở của critical path trong quản lý dự án. Dùng min-heap thay queue trong Kahn để lấy thứ tự nhỏ nhất theo từ điển.]

= Minimum Spanning Tree: Kruskal và Prim

#let P = ((0, 1), (1.2, 0), (1.2, 2), (2.6, 0), (2.6, 2), (3.8, 1))
#let E = ((0,1,"4"), (0,2,"1"), (1,2,"2"), (1,3,"5"), (2,4,"8"), (3,4,"3"), (3,5,"7"), (4,5,"6"))

== Khái niệm và cut property

*Spanning tree* của một undirected graph connected là tree nối mọi node, dùng đúng $V - 1$ edge. *MST* là spanning tree có tổng weight nhỏ nhất. Nếu các weight đôi một khác nhau thì MST là duy nhất.

*Cut* là một cách chia node thành hai nhóm $S$ và $V backslash S$. *Cut property:* với mọi cut, edge rẻ nhất nối hai nhóm thuộc một MST nào đó. Chứng minh bằng *exchange argument*: lấy một MST không chứa edge rẻ nhất $e$. Thêm $e$ vào sẽ tạo một cycle, cycle này phải băng qua cut ở một edge khác $f$ với $w(f) >= w(e)$. Đổi $f$ lấy $e$ được spanning tree không đắt hơn.

*Cycle property* đối xứng: edge đắt nhất (duy nhất) trên một cycle không thuộc MST nào. Cả Kruskal và Prim là hai cách áp dụng cut property một cách greedy.

== Kruskal

Xét edge từ rẻ đến đắt, nhận edge nếu hai đầu đang thuộc hai mảnh khác nhau.

#flow[kruskal()]
+ Sort edge theo weight.
+ Mỗi node ban đầu là một mảnh riêng.
+ Với edge `(u, v)`: nếu `find(u) != find(v)` thì `union` và nhận edge, ngược lại bỏ vì sẽ tạo cycle.
+ Dừng khi đã có $V - 1$ edge.

```py
def find(x):
    while parent[x] != x:
        parent[x] = parent[parent[x]]    # Path halving.
        x = parent[x]
    return x

def union(a, b):
    ra, rb = find(a), find(b)
    if ra == rb:
        return False                     # Đã cùng mảnh.
    if size[ra] < size[rb]:
        ra, rb = rb, ra
    parent[rb] = ra                      # Gắn tree nhỏ vào tree lớn.
    size[ra] += size[rb]
    return True

def kruskal(n, edges):
    tree = []
    for u, v, w in sorted(edges, key=lambda e: e[2]):
        if union(u, v):
            tree.append((u, v, w))
        if len(tree) == n - 1:
            break
    return tree
```

*Union-Find* (DSU) lưu mỗi mảnh như một tree, root là đại diện. `find` đi lên root, đồng thời nén path. Kết hợp *union by size*, mỗi thao tác có amortized cost $O(alpha(V))$, gần như hằng số.

#let kr(es) = graph(P, E, es: es, unit: 1.05cm)
#let k1 = ("0-2": "t")
#let k2 = k1 + ("1-2": "t")
#let k3 = k2 + ("3-4": "t")
#let k4 = k3 + ("1-3": "t")
#figure(panels((1fr, 1fr, 1fr),
  ([0-2 (w=1): nhận], kr(k1)),
  ([1-2 (w=2): nhận], kr(k2)),
  ([3-4 (w=3): nhận], kr(k3)),
  ([0-1 (w=4): bỏ, tạo cycle], kr(k3 + ("0-1": "b"))),
  ([1-3 (w=5): nhận], kr(k4)),
  ([4-5 (w=6): nhận], kr(k4 + ("4-5": "t"))),
), caption: [Kruskal. Nét đậm: đã nhận, nét đứt: đang bị từ chối.])

#tbl(("Edge", "w", "Quyết định", "Các mảnh sau bước", "Tổng"),
  ("0-2", "1", "nhận", "{0,2} {1} {3} {4} {5}", "1"),
  ("1-2", "2", "nhận", "{0,1,2} {3} {4} {5}", "3"),
  ("3-4", "3", "nhận", "{0,1,2} {3,4} {5}", "6"),
  ("0-1", "4", "bỏ", "không đổi", "6"),
  ("1-3", "5", "nhận", "{0,1,2,3,4} {5}", "11"),
  ("4-5", "6", "nhận", "{0,1,2,3,4,5}", "17"),
)

== Prim

Mọc một tree duy nhất từ start. Mỗi bước, cut chính là "trong tree" và "ngoài tree", ta lấy edge rẻ nhất băng qua cut.

#flow[prim(start)]
+ Đưa các edge của start vào min-heap.
+ Pop edge rẻ nhất `(w, u, v)`. Nếu `v` đã trong tree thì bỏ qua.
+ Thêm `v` vào tree, push các edge từ `v` ra ngoài.
+ Lặp đến khi đủ $V - 1$ edge.

```py
def prim(graph, start):
    inside = {start}
    heap = [(w, start, v) for v, w in graph[start]]
    heapify(heap)
    tree = []
    while heap and len(inside) < len(graph):
        w, u, v = heappop(heap)
        if v in inside:
            continue                  # Edge không còn băng qua cut.
        inside.add(v)
        tree.append((u, v, w))
        for x, wx in graph[v]:
            if x not in inside:
                heappush(heap, (wx, v, x))
    return tree
```

#let pr(st, es) = graph(P, E, state: st, es: es, unit: 1.05cm)
#figure(panels((1fr, 1fr, 1fr),
  ([Thêm 2 qua w=1], pr("d.c...", ("0-2": "t", "0-1": "c", "1-2": "c", "2-4": "c"))),
  ([Thêm 1 qua w=2], pr("dcd...", ("0-2": "t", "1-2": "t", "1-3": "c", "2-4": "c"))),
  ([Thêm 3 qua w=5], pr("dddc..", ("0-2": "t", "1-2": "t", "1-3": "t", "2-4": "c", "3-4": "c", "3-5": "c"))),
  ([Thêm 4 qua w=3], pr("ddddc.", ("0-2": "t", "1-2": "t", "1-3": "t", "3-4": "t", "3-5": "c", "4-5": "c"))),
  ([Thêm 5 qua w=6], pr("dddddc", ("0-2": "t", "1-2": "t", "1-3": "t", "3-4": "t", "4-5": "t"))),
), caption: [Prim từ node 0. Nét chấm là các edge ứng viên đang băng qua cut.])

== So sánh và ứng dụng

#tbl(("", "Kruskal", "Prim"),
  ("Cách mọc", "nhiều mảnh rồi gộp", "một tree duy nhất"),
  ("Cấu trúc", "sort + Union-Find", "priority queue"),
  ("Complexity", $O(E log E)$, $O((V + E) log V)$),
  ("Hợp với", "sparse, đã có edge list", "dense, có adjacency list"),
)

Với graph rất dense, Prim dùng array đạt $O(V^2)$. Graph không connected thì Kruskal cho *minimum spanning forest*. Ứng dụng: thiết kế mạng cáp và mạng điện, sinh maze bằng cách shuffle edge (randomized Kruskal), *single-linkage clustering* (dừng khi còn $k$ component).

= Bridge và articulation point (Tarjan low-link)

#let P = ((0, 0), (0, 1.6), (1, 0.8), (2.4, 0.8), (3.4, 0), (3.6, 1.6))
#let E = ((0,1), (1,2), (2,0), (2,3), (3,4), (4,5), (5,3))

== Khái niệm

*Bridge* là edge mà xoá đi thì số connected component tăng. *Articulation point* (cut vertex) là node có tính chất tương tự. Đây là các điểm yếu của network: một link hoặc một máy hỏng làm hệ thống bị chia cắt. Một edge là bridge khi và chỉ khi nó không nằm trên cycle nào.

Cách đơn giản là xoá thử từng edge rồi chạy DFS, tốn $O(E (V + E))$. Tarjan chỉ cần *một* lượt DFS.

== disc và low

- `disc[u]`: thứ tự DFS phát hiện `u` (discovery time).
- `low[u]`: `disc` nhỏ nhất mà subtree của `u` chạm tới được, đi xuống bằng tree edge và dùng tối đa một back edge.

`low[u]` trả lời câu hỏi "từ subtree này còn path khác nào leo lên cao đến đâu". Nếu subtree của con `v` không leo được lên trên `v` thì edge `u-v` là đường duy nhất.

#tbl(("Tìm", [Điều kiện (tree edge $u -> v$)], "Trực giác"),
  ("Bridge u-v", [`low[v] > disc[u]`], "subtree của v không còn đường nào khác về u"),
  ("Cut point u không phải root", [`low[v] >= disc[u]`], "subtree của v không vượt lên trên u"),
  ("Cut point u là root", "có ít nhất 2 child", "các child chỉ nối với nhau qua root"),
)

Dấu khác nhau giữa hai dòng đầu: nếu `low[v] == disc[u]`, subtree của `v` quay được về `u`. Xoá *edge* `u-v` vẫn còn path khác, nhưng xoá *node* `u` thì mất cả path khác đó. Root cần luật riêng vì không có gì ở phía trên nó.

== Flow và code

#flow[dfs(u, parent)]
+ Gán `disc[u] = low[u] = time`, tăng `time`.
+ Với neighbor chưa thăm `v` (tree edge): gọi recursive, sau đó `low[u] = min(low[u], low[v])` và kiểm tra hai điều kiện.
+ Với neighbor đã thăm khác parent (back edge): `low[u] = min(low[u], disc[v])`.
+ Cuối cùng, nếu `u` là root và có ít nhất 2 child thì `u` là cut point.

```py
def dfs(u, parent):
    global time
    disc[u] = low[u] = time
    time += 1
    children = 0
    for v in graph[u]:
        if disc[v] is None:                  # Tree edge.
            children += 1
            dfs(v, u)
            low[u] = min(low[u], low[v])     # Nhận low từ con.
            if low[v] > disc[u]:
                bridges.append((u, v))
            if parent is not None and low[v] >= disc[u]:
                cut_points.add(u)
        elif v != parent:                    # Back edge.
            low[u] = min(low[u], disc[v])    # Dùng disc, KHÔNG dùng low.
    if parent is None and children >= 2:
        cut_points.add(u)
```

*Giải thích code.* Back edge dùng `disc[v]` vì định nghĩa chỉ cho phép một back edge. Dùng `low[v]` sẽ "mượn" thêm back edge của node khác và có thể bỏ sót articulation point. `cut_points` là set vì một node có thể thoả điều kiện qua nhiều child. Nếu graph có *parallel edge*, so sánh `v != parent` không đủ: hãy truyền ID của edge đã đi vào và chỉ bỏ qua đúng edge đó. Graph không connected thì gọi `dfs` cho mọi node chưa thăm.

== Ví dụ từng bước

#let br(st, d, es) = graph(P, E, state: st, aux: d, es: es, below: (1, 5), unit: 1.08cm)
#let b1 = ("0-1": "t")
#let b2 = b1 + ("1-2": "t")
#let b3 = b2 + ("2-0": "b")
#let b4 = b3 + ("2-3": "t")
#let b5 = b4 + ("3-4": "t")
#let b6 = b5 + ("4-5": "t")
#let b7 = b6 + ("5-3": "b")
#figure(panels((1fr, 1fr, 1fr),
  ([Vào 0], br("c.....", ("0/0","","","","",""), (:))),
  ([Vào 1], br("fc....", ("0/0","1/1","","","",""), b1)),
  ([Vào 2], br("ffc...", ("0/0","1/1","2/2","","",""), b2)),
  ([Back edge 2-0], br("ffc...", ("0/0","1/1","2/0","","",""), b3)),
  ([Vào 3], br("fffc..", ("0/0","1/1","2/0","3/3","",""), b4)),
  ([Vào 4], br("ffffc.", ("0/0","1/1","2/0","3/3","4/4",""), b5)),
  ([Vào 5], br("fffffc", ("0/0","1/1","2/0","3/3","4/4","5/5"), b6)),
  ([Back edge 5-3], br("fffffc", ("0/0","1/1","2/0","3/3","4/4","5/3"), b7)),
  ([Về 4: low\[4\] = 3], br("ffffcd", ("0/0","1/1","2/0","3/3","4/3","5/3"), b7)),
  ([Về 3: low\[3\] = 3], br("fffcdd", ("0/0","1/1","2/0","3/3","4/3","5/3"), b7)),
  ([Về 2: low\[2\] giữ 0], br("ffcddd", ("0/0","1/1","2/0","3/3","4/3","5/3"), b7)),
  ([Về 1: low\[1\] = 0], br("fcdddd", ("0/0","1/0","2/0","3/3","4/3","5/3"), b7)),
), caption: [Nhãn là `disc/low`, nét đậm: tree edge, nét đứt: back edge.])

Kiểm tra điều kiện khi quay về:

#tbl(("Tree edge", "low[v]", "disc[u]", "Bridge?", "u là cut point?"),
  ("4 → 5", "3", "4", "không", "không"),
  ("3 → 4", "3", "3", "không", "có (bằng nhau)"),
  ("2 → 3", "3", "2", "có", "có"),
  ("1 → 2", "0", "1", "không", "không"),
  ("0 → 1", "0", "0", "không", "0 là root, chỉ có 1 child"),
)

#figure(graph(P, E, state: "..aa..", es: ("2-3": "t"), unit: 1.4cm),
  caption: [Kết quả: bridge `(2, 3)`, articulation point 2 và 3.])

#note("Complexity")[Một lượt DFS: $O(V + E)$ time, $O(V)$ memory. Ý tưởng low-link còn dùng để tách *biconnected component* và là nền của Tarjan SCC ở chương sau.]

= Strongly Connected Components và 2-SAT

#let P = ((0, 0.5), (1.2, 0), (1.2, 1.5), (2.5, 1), (3.6, 0.2), (4.2, 1.5))
#let E = ((0,1), (1,2), (2,0), (2,3), (3,4), (4,3), (4,5))

== Khái niệm

*SCC* là nhóm node lớn nhất trong directed graph mà mọi node tới được lẫn nhau. Gộp mỗi SCC thành một node ta được *condensation graph*. Graph này luôn là DAG: nếu có cycle giữa hai SCC thì chúng phải là cùng một SCC. Nhờ đó nhiều bài toán trên directed graph bất kỳ đưa được về bài toán trên DAG (nén SCC rồi topological sort).

== Kosaraju

*Transpose* $G^T$ là graph đảo chiều mọi edge. $G$ và $G^T$ có cùng tập SCC. Node có finish time lớn nhất nằm trong SCC *source* của condensation. Trong $G^T$, SCC đó trở thành *sink*, nên DFS từ nó không thoát ra ngoài được và thu đúng một SCC.

#flow[kosaraju()]
+ DFS trên $G$, ghi thứ tự finish.
+ Dựng transpose $G^T$.
+ Theo thứ tự finish giảm dần, mỗi lần DFS mới trên $G^T$ cho một SCC.

```py
def kosaraju(graph, n):
    seen, order = set(), []
    def first(u):
        seen.add(u)
        for v in graph[u]:
            if v not in seen:
                first(v)
        order.append(u)                  # Post-order.
    for u in range(n):
        if u not in seen:
            first(u)

    reverse = [[] for _ in range(n)]     # Transpose.
    for u in range(n):
        for v in graph[u]:
            reverse[v].append(u)

    comp = [None] * n
    def second(u, c):
        comp[u] = c
        for v in reverse[u]:
            if comp[v] is None:
                second(v, c)
    count = 0
    for u in reversed(order):            # Finish giảm dần.
        if comp[u] is None:
            second(u, count)
            count += 1
    return count, comp
```

== Tarjan

Tarjan dùng một lượt DFS và một stack riêng chứa các node chưa được xếp vào SCC nào. `low[u]` là `disc` nhỏ nhất tới được từ subtree của `u` qua các node *còn trên stack*. Nếu `low[u] == disc[u]` thì không node nào trong subtree leo lên trên `u` được, nên `u` là root của một SCC: pop stack đến `u`.

#flow[visit(u)]
+ Gán `disc[u] = low[u] = time`, push `u`.
+ Con chưa thăm: gọi recursive rồi cập nhật `low[u]` bằng `low[v]`.
+ Neighbor đang trên stack: cập nhật bằng `disc[v]`. Neighbor đã thuộc SCC khác: bỏ qua.
+ Nếu `low[u] == disc[u]`: pop đến `u`, tập pop ra là một SCC.

```py
def visit(u):
    global time
    disc[u] = low[u] = time
    time += 1
    stack.append(u)
    on_stack.add(u)
    for v in graph[u]:
        if disc[v] is None:
            visit(v)
            low[u] = min(low[u], low[v])
        elif v in on_stack:               # Chỉ xét node còn trên stack.
            low[u] = min(low[u], disc[v])
    if low[u] == disc[u]:                 # u là root của SCC.
        scc = []
        while True:
            x = stack.pop()
            on_stack.remove(x)
            scc.append(x)
            if x == u:
                break
        sccs.append(scc)
```

*Giải thích code.* `on_stack` là điểm khác biệt chính so với bridge. Edge đến một SCC đã hoàn thành là cross edge không có đường quay lại, nên không được phép làm giảm `low`.

== Ví dụ từng bước

#let tj(st, d) = graph(P, E, state: st, aux: d, below: (2, 3), directed: true, unit: 1.08cm)
#figure(panels((1fr, 1fr, 1fr),
  ([Vào 0, stack \[0\]], tj("c.....", ("0/0","","","","",""))),
  ([Vào 1, stack \[0,1\]], tj("fc....", ("0/0","1/1","","","",""))),
  ([Vào 2, stack \[0,1,2\]], tj("ffc...", ("0/0","1/1","2/0","","",""))),
  ([Vào 3, stack \[0,...,3\]], tj("fffc..", ("0/0","1/1","2/0","3/3","",""))),
  ([Vào 4, stack \[0,...,4\]], tj("ffffc.", ("0/0","1/1","2/0","3/3","4/3",""))),
  ([Vào 5, stack \[0,...,5\]], tj("fffffc", ("0/0","1/1","2/0","3/3","4/3","5/5"))),
  ([Tại 5: pop {5}], tj("fffffd", ("0/0","1/1","2/0","3/3","4/3","5/5"))),
  ([Tại 3: pop {4,3}], tj("fffddd", ("0/0","1/1","2/0","3/3","4/3","5/5"))),
  ([Tại 0: pop {2,1,0}], tj("dddddd", ("0/0","1/0","2/0","3/3","4/3","5/5"))),
), caption: [Tarjan. Nhãn là `disc/low`, màu vàng nhạt: đang trên stack, xanh nhạt: đã thuộc một SCC.])

#figure(graph(((0, 0), (1.8, 0), (3.6, 0)), ((0,1), (1,2)), names: ("0,1,2", "3,4", "5"), directed: true, unit: 1.3cm),
  caption: [Condensation graph: {0,1,2} là source, {5} là sink.])

#tbl(("", "Kosaraju", "Tarjan"),
  ("Số lượt DFS", "2", "1"),
  ("Cần transpose", "có", "không"),
  ("Thứ tự SCC trả ra", "topological", "reverse topological"),
  ("Complexity", $O(V + E)$, $O(V + E)$),
)

== Ứng dụng: 2-SAT

*SAT* hỏi có cách gán true/false cho các biến để công thức đúng hay không. Ở dạng *2-SAT*, mỗi clause có đúng 2 literal. SAT tổng quát là NP-complete, còn 2-SAT giải được trong linear time.

Clause $(a or b)$ tương đương hai phép implication $not a -> b$ và $not b -> a$. Mỗi literal là một node, mỗi phép implication là một edge của *implication graph*. Công thức unsatisfiable khi và chỉ khi tồn tại biến $x$ mà $x$ và $not x$ cùng một SCC, vì khi đó $x$ imply negation của chính nó và ngược lại.

Nếu satisfiable: với mỗi biến, gán true cho literal đứng *sau* trong topological order của condensation. Với index SCC của Tarjan (reverse topological), đó là literal có index *nhỏ hơn*.

```py
def two_sat(n, clauses):              # Literal: 2*x là x, 2*x+1 là not x.
    graph = [[] for _ in range(2 * n)]
    for a, b in clauses:              # a ^ 1 là negation của a.
        graph[a ^ 1].append(b)
        graph[b ^ 1].append(a)
    comp = tarjan(graph)              # comp[node] = index SCC.
    if any(comp[2*x] == comp[2*x + 1] for x in range(n)):
        return None                   # Unsatisfiable.
    return [comp[2*x] < comp[2*x + 1] for x in range(n)]
```

Ví dụ $(x or y) and (not x or y) and (not y or z)$:

#figure(graph(((0, 0), (2, 0), (4, 0), (0, 1.5), (2, 1.5), (4, 1.5)),
  ((3,1), (4,0), (0,1), (4,3), (1,2), (5,4)), names: ("x", "y", "z", "¬x", "¬y", "¬z"),
  state: ".aaa..", directed: true, unit: 1.3cm),
  caption: [Implication graph. Node được highlight là một solution: x = false, y = true, z = true.])

Solution không duy nhất: code ở trên trả về x = y = z = true, cũng thoả công thức. Kiểm tra solution trong hình: clause 1 đúng nhờ `y`, clause 2 đúng nhờ `not x`, clause 3 đúng nhờ `z`.

= Random walk và Markov chain

== Khái niệm

*Random walk:* đứng tại một node, chọn một outgoing edge theo probability rồi đi tiếp. Đây là một *Markov chain*: bước tiếp theo chỉ phụ thuộc *state* hiện tại, không phụ thuộc lịch sử (Markov property).

*Transition matrix* $P$ có $P_(i j)$ là probability đi từ $i$ sang $j$, mỗi hàng có tổng bằng 1. Probability distribution $v_t$ (một row vector) tiến hoá theo $v_(t+1) = v_t P$, suy ra $v_t = v_0 P^t$. *Stationary distribution* $pi$ thoả $pi = pi P$ và $sum_i pi_i = 1$.

== Flow và code

#flow[step(v) và sample(u)]
+ `step`: mỗi state `i` chia probability `v[i]` cho các neighbor theo tỷ lệ trên edge.
+ `sample`: lấy số random $r$ trong $[0, 1)$, cộng dồn probability các edge, chọn edge đầu tiên làm tổng vượt $r$.

```py
def step(v):                          # Một bước của cả phân phối.
    nxt = [0.0] * len(v)
    for i in range(len(v)):
        for j, p in neighbors(i):
            nxt[j] += v[i] * p
    return nxt

def sample(u):                        # Một bước random từ u.
    r, c = random(), 0.0
    for v, p in neighbors(u):
        c += p
        if r < c:
            return v
    return v                          # Phòng sai số floating point.
```

`step` tốn $O(V + E)$. `sample` tốn $O(deg u)$, có thể giảm bằng binary search trên tổng cộng dồn hoặc alias method ($O(1)$).

== Ví dụ: Weather Markov chain

State 0 là Sunny, state 1 là Rainy: $P = mat(0.9, 0.1; 0.5, 0.5)$.

#tbl(("t", "Từ Sunny [p0, p1]", "Từ Rainy [p0, p1]"),
  ("0", "[1.000, 0.000]", "[0.000, 1.000]"),
  ("1", "[0.900, 0.100]", "[0.500, 0.500]"),
  ("2", "[0.860, 0.140]", "[0.700, 0.300]"),
  ("3", "[0.844, 0.156]", "[0.780, 0.220]"),
  ("4", "[0.838, 0.162]", "[0.812, 0.188]"),
)

#figure(chart((0, 1, 2, 3, 4), (([từ Sunny], (1, .9, .86, .844, .838)), ([từ Rainy], (0, .5, .7, .78, .812))), 1.0,
  ((0, "0.00"), (0.25, "0.25"), (0.5, "0.50"), (0.75, "0.75"), (1.0, "1.00")), xlabel: "bước t", w: 8cm, h: 4.2cm),
  caption: [p0 hội tụ về cùng một giá trị từ hai điểm xuất phát.])

Tính $pi$: từ $pi_0 = 0.9 pi_0 + 0.5 pi_1$ ta có $0.1 pi_0 = 0.5 pi_1$. Kết hợp $pi_0 + pi_1 = 1$ được $pi_0 = 5 slash 6$. Sai số sau mỗi bước nhân với $0.4$, là eigenvalue thứ hai của $P$.

== Tính chất

#tbl(("Tính chất", "Ý nghĩa", "Hệ quả (chain hữu hạn)"),
  ("irreducible", "mọi state tới được nhau (một SCC)", "π tồn tại và duy nhất"),
  ("aperiodic", "không bị khoá vào period cố định", "cùng với irreducible: v(t) hội tụ về π"),
  ("absorbing state", "đã vào thì không ra được", "nếu mọi state đều tới được nó, probability dồn về đó"),
)

#note("PageRank")[PageRank là stationary distribution của một người lướt web random. Với *damping factor* $d approx 0.85$, người đó theo link với probability $d$ và nhảy đến trang bất kỳ với probability $1 - d$. Cách này làm chain irreducible và aperiodic, tránh bị kẹt trong một nhóm trang.]

= Max flow và min cut: Dinic

#let P = ((0, 1), (1.3, 0), (1.3, 2), (3, 0), (3, 2), (4.3, 1))
#let N = ("s", "a", "b", "c", "d", "t")
#let E(l) = ((0,1,l.at(0)), (0,2,l.at(1)), (1,3,l.at(2)), (1,4,l.at(3)), (2,4,l.at(4)), (3,5,l.at(5)), (4,5,l.at(6)), (4,3,l.at(7)))

== Khái niệm

Mỗi edge có *capacity*. Cần đẩy lượng lớn nhất từ *source* $s$ đến *sink* $t$, sao cho flow trên mỗi edge không vượt capacity và tại mọi node trung gian, lượng vào bằng lượng ra (*flow conservation*).

*Residual graph* cho biết còn thay đổi được bao nhiêu: edge `u -> v` còn lại `capacity - flow`, và có một *reverse edge* `v -> u` với residual bằng `flow`. Đi qua reverse edge nghĩa là *rút lại* flow đã đẩy, nhờ đó một quyết định sớm và sai vẫn sửa được. *Augmenting path* là path từ $s$ đến $t$ trong residual graph.

== Max-flow min-cut theorem

Một *s-t cut* chia node thành $S$ (chứa $s$) và $T$ (chứa $t$). Capacity của cut là tổng capacity các edge đi từ $S$ sang $T$. Mọi flow phải băng qua cut nên $"flow" <= "capacity(cut)"$. Khi không còn augmenting path, lấy $S$ là tập node tới được từ $s$: mọi edge từ $S$ sang $T$ đã đầy, mọi edge từ $T$ về $S$ có flow 0. Vậy flow bằng đúng capacity của cut này, nên flow là lớn nhất và cut là nhỏ nhất.

== Ý tưởng của Dinic

Ford-Fulkerson tìm từng augmenting path bất kỳ. Dinic làm theo *phase*:

- BFS từ $s$ để gán `level` và dựng *level graph*: chỉ giữ edge đi từ level $L$ sang $L+1$.
- DFS đẩy flow trên level graph đến khi không còn path (*blocking flow*).

Sau mỗi phase, distance từ $s$ đến $t$ trong residual graph tăng ít nhất 1, nên có nhiều nhất $V - 1$ phase.

#flow[max_flow(s, t)]
+ BFS tính `level`. Nếu không tới được $t$ thì kết thúc.
+ Đặt `pointer[u] = 0` cho mọi node.
+ Lặp DFS từ $s$, mỗi lần đẩy một lượng bằng *bottleneck* của path.
+ Khi DFS trả 0, quay lại bước 1.

```py
def max_flow(s, t):
    global pointer
    total = 0
    while bfs_levels(s, t):              # Một phase.
        pointer = [0] * n                # Current-arc optimisation.
        while (f := dfs(s, t, INF)) > 0:
            total += f
    return total

def dfs(u, t, limit):
    if u == t:
        return limit
    while pointer[u] < len(graph[u]):
        e = graph[u][pointer[u]]
        if e.cap > 0 and level[e.to] == level[u] + 1:
            f = dfs(e.to, t, min(limit, e.cap))
            if f > 0:
                e.cap -= f               # Bớt residual chiều đi.
                e.rev.cap += f           # Thêm residual chiều về.
                return f
        pointer[u] += 1                  # Edge này đã vô dụng trong phase.
    return 0
```

*Giải thích code.* `e.cap` là residual capacity. `pointer[u]` nhớ edge đang xét: edge đã không đẩy được thì không xét lại trong cùng phase. Edge vừa đẩy thành công *không* tăng pointer vì có thể còn dư.

== Ví dụ từng bước

#let fl(l, es, st: none) = graph(P, E(l), names: N, es: es, state: st, directed: true, unit: 1.3cm)
#figure(panels((1fr, 1fr),
  ([Ban đầu: flow/capacity], fl(("0/10","0/10","0/4","0/8","0/9","0/10","0/10","0/6"), (:))),
  ([s-a-c-t: +4, tổng 4], fl(("4/10","0/10","4/4","0/8","0/9","4/10","0/10","0/6"), ("0-1":"t","1-3":"t","3-5":"t"))),
  ([s-a-d-t: +6, tổng 10], fl(("10/10","0/10","4/4","6/8","0/9","4/10","6/10","0/6"), ("0-1":"t","1-4":"t","4-5":"t"))),
  ([s-b-d-t: +4, tổng 14], fl(("10/10","4/10","4/4","6/8","4/9","4/10","10/10","0/6"), ("0-2":"t","2-4":"t","4-5":"t"))),
  ([s-b-d-c-t: +5, tổng 19], fl(("10/10","9/10","4/4","6/8","9/9","9/10","10/10","5/6"), ("0-2":"t","2-4":"t","4-3":"t","3-5":"t"))),
  ([Min cut = 19, S = {s, b}], fl(("10/10","9/10","4/4","6/8","9/9","9/10","10/10","5/6"), ("0-1":"b","2-4":"b"), st: "a.a...")),
), caption: [Nét đậm: augmenting path. Nét đứt: edge thuộc min cut.])

Ba path đầu dài 3 edge và thuộc phase 1. Path thứ tư dài 4 edge, thuộc phase 2. Min cut gồm `s -> a` (10) và `b -> d` (9), tổng 19, đúng bằng max flow.

== Khi nào cần reverse edge

Xét `s->a`, `s->b`, `a->b`, `a->t`, `b->t`, mỗi edge capacity 1. Nếu path đầu tiên là `s-a-b-t` thì không còn path thuận nào. Path thứ hai `s-b-a-t` đi ngược `a->b`: nó huỷ 1 đơn vị trên edge đó. Kết quả là hai path thật `s-a-t` và `s-b-t`, max flow 2.

#note("Complexity và mô hình hoá")[Dinic: $O(V^2 E)$ tổng quát, $O(E sqrt(V))$ cho bipartite matching. Nhiều source, nhiều sink: thêm *super source* nối tới mọi source và *super sink* nhận từ mọi sink với capacity infinity. Capacity trên node: tách node thành `in` và `out` nối bằng một edge mang capacity đó.]

= Bipartite graph và matching

#let P = ((0, 0), (0, 0.9), (0, 1.8), (2.2, 0), (2.2, 0.9), (2.2, 1.8))
#let E = ((0,3), (0,4), (1,3), (2,4), (2,5))

== Khái niệm

Graph *bipartite* chia được node thành hai phía sao cho mọi edge nối hai phía khác nhau. Điều này tương đương với việc không có *odd cycle*. Kiểm tra bằng BFS tô 2 màu:

```py
def two_color(graph, n):
    color = [None] * n
    for s in range(n):
        if color[s] is None:
            color[s] = 0
            queue = deque([s])
            while queue:
                u = queue.popleft()
                for v in graph[u]:
                    if color[v] is None:
                        color[v] = 1 - color[u]    # Màu đối.
                        queue.append(v)
                    elif color[v] == color[u]:
                        return None                # Odd cycle.
    return color
```

*Matching* là tập edge không chung endpoint. *Augmenting path* bắt đầu và kết thúc ở node trống, xen kẽ edge chưa chọn và đã chọn. Đảo trạng thái mọi edge trên path làm matching tăng đúng 1. *Berge's lemma:* matching là lớn nhất khi và chỉ khi không còn augmenting path.

== Flow và code (Kuhn)

#flow[với mỗi u bên trái]
+ Reset `visited`.
+ Với mỗi neighbor `v` chưa visit: nếu `v` trống, ghép luôn.
+ Nếu `v` đã ghép, thử tìm chỗ khác cho đối tác của `v` (recursion). Thành công thì `v` chuyển sang `u`.

```py
def max_matching(left):
    match = {}                           # match[v] = node trái đang ghép với v.
    def try_kuhn(u, visited):
        for v in graph[u]:
            if v in visited:
                continue
            visited.add(v)
            if v not in match or try_kuhn(match[v], visited):
                match[v] = u             # Đảo trạng thái khi quay về.
                return True
        return False
    for u in left:
        try_kuhn(u, set())               # visited mới cho mỗi u.
    return match
```

== Ví dụ từng bước

#let bm(es, st) = graph(P, E, es: es, state: st, unit: 1.08cm)
#figure(panels((1fr, 1fr),
  ([Bước 1: ghép 0-3], bm(("0-3":"t"), "a..a..")),
  ([Bước 2: node 1, path 1-3-0-4], bm(("1-3":"b","0-3":"t","0-4":"b"), "ac.aa.")),
  ([Bước 3: đảo trạng thái], bm(("1-3":"t","0-4":"t"), "aa.aa.")),
  ([Bước 4: node 2 ghép 5], bm(("1-3":"t","0-4":"t","2-5":"t"), "aaaaaa")),
), caption: [Trái: 0, 1, 2. Phải: 3, 4, 5. Nét đậm: đã ghép, nét đứt: sẽ được chọn.])

Ở bước 4, node 2 thử node 4 trước. Đối tác của 4 là 0, nhưng 0 chỉ còn node 3 đã thuộc 1, và 1 không có lựa chọn khác. Nhánh này thất bại nên 2 ghép với 5.

== Liên hệ và mở rộng

*König's theorem:* trong bipartite graph, size của maximum matching bằng size của *minimum vertex cover*. *Hall's theorem:* mọi node bên trái được ghép khi và chỉ khi mọi subset $S$ bên trái có ít nhất $abs(S)$ neighbor.

#tbl(("Bài toán", "Cách làm"),
  ("Nhiều cặp nhất", [Kuhn $O(V E)$, Hopcroft-Karp $O(E sqrt(V))$, Dinic với capacity 1]),
  ("Tổng weight tốt nhất", "Hungarian, min cost flow"),
  ("Graph không bipartite", "Blossom (Edmonds)"),
)

= Graph coloring

== Khái niệm

*Proper coloring* gán màu cho node sao cho hai node kề nhau khác màu. *Chromatic number* $chi(G)$ là số màu ít nhất. Kiểm tra $k = 2$ chính là kiểm tra bipartite. Với $k >= 3$ bài toán là NP-complete. Lower bound: size của clique lớn nhất. Upper bound của greedy: $Delta + 1$, với $Delta$ là degree lớn nhất.

== DSATUR

*Saturation* của một node là số màu khác nhau đang có ở hàng xóm. DSATUR luôn chọn node chưa tô có saturation cao nhất (hoà thì chọn degree cao), tức node bị ràng buộc nhiều nhất. Chọn như vậy làm branch không có solution lộ ra sớm. Dùng một mình thì DSATUR là greedy heuristic. Kết hợp *backtracking* như dưới đây thì cho đáp án chính xác.

#flow[solve()]
+ Chọn node `u` theo (saturation, degree).
+ Không còn node nào: thành công.
+ Thử từng màu chưa xuất hiện ở hàng xóm, tối đa một màu mới.
+ Gọi recursive. Nếu thất bại thì gỡ màu (backtrack) và thử màu khác.

```py
def solve(used):
    u = pick_max(saturation, degree)     # Trong các node chưa tô.
    if u is None:
        return True
    for c in range(min(k, used + 1)):    # Các màu chưa dùng là tương đương.
        if all(color[v] != c for v in graph[u]):
            color[u] = c
            if solve(max(used, c + 1)):
                return True
            color[u] = None              # Backtrack.
    return False
```

*Giải thích code.* `used` là số màu đã dùng. Chỉ cho thử thêm *một* màu mới (*symmetry breaking*), vì mọi màu chưa dùng cho kết quả như nhau sau khi đổi tên. Muốn tìm $chi(G)$, gọi với $k = 1, 2, 3, dots$ đến khi thành công.

== Ví dụ: wheel graph

#let P = ((0, 1), (0.8, 0), (2.2, 0), (3, 1), (1.5, 2.3), (1.5, 1))
#let E = ((0,1), (1,2), (2,3), (3,4), (4,0), (5,0), (5,1), (5,2), (5,3), (5,4))
#let col(st, d) = graph(P, E, state: st, aux: d, below: (4,), unit: 1.08cm)
#figure(panels((1fr, 1fr, 1fr),
  ([Tô node 5 màu 1], col(".....1", ("1","1","1","1","1","c1"))),
  ([Tô node 0 màu 2], col("2....1", ("c2","2","1","1","2","c1"))),
  ([Tô node 1 màu 3], col("23...1", ("c2","c3","2","1","2","c1"))),
  ([Tô node 2 màu 2], col("232..1", ("c2","c3","c2","2","2","c1"))),
  ([Tô node 3 màu 3], col("2323.1", ("c2","c3","c2","c3","3","c1"))),
  ([Tô node 4 màu 4], col("232341", ("c2","c3","c2","c3","c4","c1"))),
), caption: [`c1` đến `c4` là màu đã tô. Số đứng một mình là saturation của node chưa tô.])

Cần 4 màu: vòng ngoài là odd cycle nên cần 3 màu, tâm kề với tất cả nên cần thêm màu thứ tư. Ứng dụng: exam scheduling (node là môn, edge nối hai môn có chung sinh viên), *register allocation* trong compiler, gán tần số.

== Dạng bài k-coloring: Exam Scheduling

*Đề bài.* Có $n$ môn thi và danh sách cặp môn có chung sinh viên. Xếp mỗi môn vào một trong $k$ slot sao cho hai môn chung sinh viên không trùng slot. Trả về một schedule, hoặc báo không thể.

*Mô hình hoá.* Môn là node, cặp conflict là edge, slot là màu. Đây đúng là bài *k-coloring* (còn gọi là M-coloring). Dấu hiệu nhận ra dạng này: "chia thành $k$ nhóm", "hai phần tử conflict không được cùng nhóm".

*Chọn cách giải theo k và ràng buộc.*

#tbl(("Trường hợp", "Cách giải", "Complexity"),
  ($k = 1$, "chỉ được khi không có edge nào", $O(E)$),
  ($k = 2$, "kiểm tra bipartite bằng BFS", $O(V + E)$),
  ($k > Delta$, "greedy: luôn còn màu trống", $O(V + E)$),
  ([$k >= 3$ tổng quát], "backtracking (NP-complete)", $O(k^V dot Delta)$),
)

== Backtracking cơ bản

#flow[solve(u)]
+ Nếu `u == n`: mọi môn đã có slot, thành công.
+ Thử lần lượt slot 1 đến $k$.
+ Slot hợp lệ nếu không neighbor nào đang dùng nó. Gán rồi gọi `solve(u + 1)`.
+ Nếu branch con thất bại: gỡ slot và thử slot kế tiếp.
+ Hết slot: trả false để tầng trên đổi lựa chọn.

#block(breakable: false)[
```py
def k_coloring(graph, k):
    n = len(graph)
    color = [0] * n                      # 0 là chưa tô.

    def solve(u):
        if u == n:
            return True
        for c in range(1, k + 1):
            if all(color[v] != c for v in graph[u]):
                color[u] = c             # Chọn.
                if solve(u + 1):         # Đi sâu.
                    return True
                color[u] = 0             # Bỏ chọn.
        return False

    return color if solve(0) else None
```
]

=== Trace với n = 6, k = 3

Edge: `0-1, 0-4, 1-2, 1-3, 2-3, 2-4, 2-5, 3-5, 4-5`.

#let kx(st) = graph(((0, 0), (1.5, 0), (2.6, 1), (3.6, 0), (0.8, 1.8), (3.6, 1.8)),
  ((0,1), (0,4), (1,2), (1,3), (2,3), (2,4), (2,5), (3,5), (4,5)), state: st, unit: 1.1cm)
#figure(panels((1fr, 1fr),
  ([Tô 0, 1, 2, 3], kx("1213..")),
  ([Tô 4 = 2, node 5 hết màu], kx("12132.")),
  ([Backtrack: đổi 4 = 3], kx("12133.")),
  ([Tô 5 = 2: xong], kx("121332")),
), caption: [Số 1, 2, 3 tương ứng ba màu: vàng, xanh dương, xanh lá.])

#tbl(("Bước", "Thao tác", "color[0..5]"),
  ("1", "node 0 = 1", "1 0 0 0 0 0"),
  ("2", "node 1 = 2", "1 2 0 0 0 0"),
  ("3", "node 2 = 1", "1 2 1 0 0 0"),
  ("4", "node 3 = 3", "1 2 1 3 0 0"),
  ("5", "node 4 = 2", "1 2 1 3 2 0"),
  ("6", "node 5 kẹt: neighbor 2, 3, 4 dùng đủ ba màu", "1 2 1 3 2 0"),
  ("7", "gỡ node 4", "1 2 1 3 0 0"),
  ("8", "node 4 = 3", "1 2 1 3 3 0"),
  ("9", "node 5 = 2", "1 2 1 3 3 2"),
)

Kết quả: slot 1 gồm môn 0 và 2, slot 2 gồm môn 1 và 5, slot 3 gồm môn 3 và 4. Graph có triangle `1-2-3` nên không thể dùng ít hơn 3 slot.

== Optimization

Ba kỹ thuật cắt branch thường dùng:

- *Forward checking:* mỗi node giữ tập màu còn dùng được dưới dạng bitmask. Một neighbor hết màu thì backtrack ngay. Ở bước 5, node 5 hết màu được phát hiện mà không cần đi xuống.
- *MRV* (minimum remaining values): tô node còn ít màu nhất trước, hoà thì chọn degree cao. Đây chính là tinh thần của DSATUR.
- *Symmetry breaking:* chỉ cho mở thêm một màu mới mỗi lần, vì đổi tên màu không tạo ra solution khác về bản chất.

```py
def k_coloring_fast(graph, k):
    n = len(graph)
    color = [0] * n
    dom = [(1 << k) - 1] * n             # Bit c bật: còn dùng được màu c.

    def solve(done, used):
        if done == n:
            return True
        u = min((v for v in range(n) if not color[v]),     # MRV.
                key=lambda v: (bin(dom[v]).count("1"), -len(graph[v])))
        for c in range(min(k, used + 1)):
            if not dom[u] >> c & 1:
                continue
            color[u] = c + 1
            changed = [v for v in graph[u]
                       if not color[v] and dom[v] >> c & 1]
            for v in changed:
                dom[v] ^= 1 << c         # Xoá màu khỏi neighbor.
            if all(dom[v] for v in changed):
                if solve(done + 1, max(used, c + 1)):
                    return True
            for v in changed:
                dom[v] ^= 1 << c         # Khôi phục.
            color[u] = 0
        return False

    return color if solve(0, 0) else None
```

== Biến thể thường gặp

- *Số màu ít nhất:* thử $k = 1, 2, 3, dots$ đến khi có solution.
- *Đếm số cách tô:* không dừng ở solution đầu, cộng kết quả mọi branch. Branch này phải bỏ symmetry breaking.
- *Flower Planting With No Adjacent:* 4 màu, degree tối đa 3. Vì $k > Delta$ nên greedy đủ, không cần backtracking.
- *Màu cố định sẵn* (Sudoku): gán trước và thu hẹp `dom` của neighbor. Sudoku là 9-coloring trên graph 81 node.

```py
def count_colorings(graph, k):
    color = [0] * len(graph)

    def solve(u):
        if u == len(graph):
            return 1
        total = 0
        for c in range(1, k + 1):
            if all(color[v] != c for v in graph[u]):
                color[u] = c
                total += solve(u + 1)
                color[u] = 0
        return total

    return solve(0)
```

= Clique, independent set, vertex cover

#let P = ((0, 0), (1.3, 0), (2.6, 0), (2.6, 1.6), (0.65, 1.4), (3.9, 0.8))
#let E = ((0,1), (0,4), (1,4), (1,2), (2,3), (2,5), (3,5), (3,4))
#let cg(st, es: (:)) = graph(P, E, state: st, es: es, unit: 1.08cm)

== Khái niệm và liên hệ

- *Clique:* tập node mà mọi cặp đều có edge.
- *Independent set:* tập node không có cặp nào nối nhau.
- *Vertex cover:* tập node sao cho mọi edge có ít nhất một đầu nằm trong tập.

$S$ là clique trong $G$ khi và chỉ khi $S$ là independent set trong *complement* $overline(G)$. $S$ là independent set khi và chỉ khi $V backslash S$ là vertex cover: không edge nào nằm trọn trong $S$ nghĩa là edge nào cũng chạm phần còn lại. Vậy ba bài toán khó tương đương nhau.

#figure(panels((1fr, 1fr, 1fr),
  ([Clique {0,1,4}], cg("aa..a.", es: ("0-1":"t","0-4":"t","1-4":"t"))),
  ([Independent set {0,2}], cg("a.a...")),
  ([Vertex cover {1,3,4,5}], cg(".a.aaa")),
), caption: [Cùng một graph. Independent set và vertex cover ở đây là phần bù của nhau.])

== Bron-Kerbosch

Liệt kê mọi *maximal clique* (không mở rộng thêm được) bằng backtracking với ba tập: `R` là clique đang xây, `P` là candidate còn thêm được, `X` là node đã xét xong (để không báo cáo trùng).

#flow[bron_kerbosch(R, P, X)]
+ Nếu `P` và `X` đều rỗng: `R` là maximal clique.
+ Chọn *pivot* có nhiều neighbor trong `P` nhất.
+ Chỉ rẽ branch trên các node trong `P` không kề pivot.
+ Sau mỗi branch, chuyển `v` từ `P` sang `X`.

```py
def bron_kerbosch(R, P, X):
    if not P and not X:
        report(R)
        return
    if not P:
        return                             # R không maximal.
    pivot = max(P | X, key=lambda u: len(P & N[u]))
    for v in list(P - N[pivot]):
        bron_kerbosch(R | {v}, P & N[v], X & N[v])
        P = P - {v}
        X = X | {v}
```

*Vì sao pivot đúng:* một maximal clique không chứa node nào ngoài `N[pivot]` thì có thể thêm pivot vào. Vậy mọi maximal clique đều chứa pivot hoặc một non-neighbor của nó.

#tbl(("Bước", "R", "P", "X", "Kết quả"),
  ("gốc", "{}", "{0..5}", "{}", "pivot 1, rẽ branch 1, 3, 5"),
  ("chọn 1", "{1}", "{0,2,4}", "{}", "pivot 0, rẽ branch 0, 2"),
  ("chọn 0 rồi 4", "{0,1,4}", "{}", "{}", "báo cáo"),
  ("chọn 2", "{1,2}", "{}", "{}", "báo cáo"),
  ("chọn 3", "{3}", "{2,4,5}", "{}", "pivot 2, rẽ branch 2, 4"),
  ("chọn 2 rồi 5", "{2,3,5}", "{}", "{}", "báo cáo"),
  ("chọn 4", "{3,4}", "{}", "{}", "báo cáo"),
  ("chọn 5", "{5}", "{2}", "{3}", "P con của N[pivot 3], không rẽ branch"),
)

== Complexity và approximation

#tbl(("Bài toán", "Exact", "Nhanh"),
  ("Maximum clique", [Bron-Kerbosch $O(3^(V slash 3))$], "greedy heuristic"),
  ("Minimum vertex cover", "V trừ maximum independent set", "2-approximation bằng maximal matching"),
  ("Bipartite graph", "König: polynomial", ""),
)

*2-approximation:* lặp chọn một edge chưa được cover rồi lấy *cả hai* đầu. Các edge đã chọn không chung endpoint, nên solution optimal phải lấy ít nhất một node cho mỗi edge. Vậy ta dùng không quá 2 lần solution optimal.

= Hamiltonian path và cycle

#let P = ((0, 0), (1.6, 0), (0, 1.6), (1.6, 1.6), (2.7, 0.8))
#let E = ((0,1), (0,2), (1,3), (1,4), (2,3), (3,4))

== Khái niệm

*Hamiltonian path* đi qua mọi *node* đúng một lần. *Hamiltonian cycle* thêm điều kiện quay về điểm đầu. Bài toán là NP-complete. Khác với Eulerian, không có điều kiện degree đơn giản vừa cần vừa đủ. Chỉ có điều kiện đủ, ví dụ *Dirac*: nếu $V >= 3$ và mọi degree $>= V slash 2$ thì có Hamiltonian cycle.

== Bitmask DP

Brute force thử $V!$ permutation. Nhận xét: để nối tiếp một path, ta chỉ cần biết *tập node đã đi* và *node cuối*, không cần thứ tự bên trong. Tập node biểu diễn bằng một số nguyên $V$ bit (*bitmask*). `ends[mask]` là tập node có thể kết thúc một path đi qua đúng các node trong `mask`.

#flow[hamiltonian()]
+ Khởi tạo `ends[{v}] = {v}`. Khi tìm cycle chỉ khởi tạo từ node 0.
+ Duyệt `mask` tăng dần, nên mọi subset đã được tính trước.
+ `v` kết thúc được `mask` nếu `ends[mask - v]` chứa một node có edge đến `v`.
+ Path tồn tại nếu `ends[all]` không rỗng. Cycle tồn tại nếu thêm điều kiện một node trong đó có edge về 0.

```py
def hamiltonian_cycle(adj, n):          # adj[v] là bitmask các in-neighbor.
    ends = [0] * (1 << n)
    ends[1] = 1                         # Path chỉ có node 0.
    for mask in range(1, 1 << n):
        for v in range(1, n):
            bit = 1 << v
            if mask & bit and ends[mask ^ bit] & adj[v]:
                ends[mask] |= bit
    full = (1 << n) - 1
    return ends[full] & adj[0] != 0     # Đóng cycle về node 0.
```

*Giải thích code.* `mask & bit` kiểm tra `v` thuộc tập, `mask ^ bit` bỏ `v` ra khỏi tập, `ends[...] & adj[v]` hỏi trong một phép toán "có node cuối nào nối tới `v` không". Nhờ đó time là $O(2^V V)$ và memory $O(2^V)$ số nguyên.

#let hg(st, es) = graph(P, E, state: st, es: es, unit: 1.08cm)
#figure(panels((1fr, 1fr, 1fr),
  ([mask {0,1}, cuối 1], hg("dc...", ("0-1":"t"))),
  ([mask {0,1,4,3}, cuối 3], hg("dd.cd", ("0-1":"t","1-4":"t","3-4":"t"))),
  ([mask đầy, cuối 2: cycle], hg("aaaaa", ("0-1":"t","1-4":"t","3-4":"t","2-3":"t","0-2":"t"))),
), caption: [Một branch của DP tạo ra cycle 0, 1, 4, 3, 2, 0.])

#let lg(x) = calc.log(x, base: 10)
#let vs = (2, 6, 11, 16, 20)
#figure(chart(vs, (
  ([V!], vs.map(v => lg(calc.fact(v)))),
  ([$2^V V^2$], vs.map(v => lg(calc.pow(2, v) * v * v))),
  ([$V^3$], vs.map(v => lg(v * v * v))),
), 20, ((0, "1e0"), (5, "1e5"), (10, "1e10"), (15, "1e15"), (20, "1e20")), xlabel: "V", w: 9cm, h: 4.5cm),
  caption: [Số phép tính theo V (log scale).])

= Traveling Salesperson Problem

== Bài toán

*TSP* tìm Hamiltonian cycle có tổng weight nhỏ nhất. Đây là bài toán NP-hard kinh điển trong giao hàng, khoan mạch in và lập lịch. Khi distance thoả *triangle inequality* (metric TSP) thì có approximation algorithm với bound đảm bảo, ví dụ Christofides (1.5 lần cost optimal).

== Held-Karp (optimal)

`dp[mask][v]` là cost rẻ nhất xuất phát từ 0, đi qua đúng tập `mask`, kết thúc tại `v`. Đây là bitmask DP của chương trước, thay câu hỏi "có hay không" bằng "rẻ nhất bao nhiêu".

```py
def held_karp(w, n):
    dp = [[INF] * n for _ in range(1 << n)]
    dp[1][0] = 0                             # mask {0}, đứng ở 0.
    for mask in range(1, 1 << n):
        for v in range(n):
            if dp[mask][v] == INF:
                continue
            for u in range(n):
                if mask & (1 << u):
                    continue                 # u đã đi qua.
                nxt = mask | (1 << u)
                dp[nxt][u] = min(dp[nxt][u], dp[mask][v] + w[v][u])
    full = (1 << n) - 1
    return min(dp[full][v] + w[v][0] for v in range(1, n))
```

Time $O(2^V V^2)$, memory $O(2^V V)$, dùng được đến khoảng 20 node.

== Heuristic: nearest neighbor và 2-opt

*Nearest neighbor* dựng tour ban đầu: từ node hiện tại luôn đi đến node chưa thăm gần nhất. *2-opt* cải thiện tour: chọn hai edge $(a, b)$ và $(c, d)$, thay bằng $(a, c)$ và $(b, d)$ nếu ngắn hơn. Để tour vẫn liền mạch, đoạn từ $b$ đến $c$ phải được đảo ngược. Với distance Euclidean, hai edge bắt chéo luôn gỡ được theo cách này.

#flow[two_opt(tour)]
+ Xét mọi cặp edge không kề nhau.
+ Nếu đổi làm tour ngắn hơn thì đảo đoạn giữa.
+ Lặp đến khi một lượt không còn cải thiện.

```py
def two_opt(tour):
    improved = True
    while improved:
        improved = False
        n = len(tour)
        for i in range(1, n - 1):
            for j in range(i + 1, n):
                a, b = tour[i - 1], tour[i]
                c, d = tour[j], tour[(j + 1) % n]
                if dist(a, c) + dist(b, d) < dist(a, b) + dist(c, d) - 1e-9:
                    tour[i:j+1] = tour[i:j+1][::-1]    # Đảo đoạn b..c.
                    improved = True
    return tour
```

Ngưỡng `1e-9` tránh lặp vô hạn do sai số floating point. Ví dụ với 5 điểm $0(0,0)$, $1(10,6)$, $2(10,0)$, $3(0,6)$, $4(5,8)$:

#let P = ((0, 1.6), (3, 0.4), (3, 1.6), (0, 0.4), (1.5, 0))
#let tour(t) = {
  let es = range(5).map(i => (t.at(i), t.at(calc.rem(i + 1, 5))))
  graph(P, es, unit: 1.25cm, es: es.fold((:), (d, e) => d + ((str(e.at(0)) + "-" + str(e.at(1))): "t")))
}
#figure(panels((1fr, 1fr, 1fr),
  ([Ban đầu 0-1-2-3-4: dài 44.14], tour((0,1,2,3,4))),
  ([Sau lần đảo 1: 40.82], tour((0,2,1,3,4))),
  ([Sau lần đảo 2: 32.77], tour((0,2,1,4,3))),
), caption: [Hai lần đảo đoạn gỡ hết chỗ bắt chéo. 32.77 cũng là tour optimal của ví dụ này.])

#tbl(("Cách", "Đảm bảo", "Complexity"),
  ("Held-Karp", "optimal", $O(2^V V^2)$),
  ("Nearest neighbor", "không", $O(V^2)$),
  ("2-opt", "local optimum", $O(V^2) "mỗi lượt"$),
)

= Eulerian path và cycle: Hierholzer

== Khái niệm và điều kiện tồn tại

*Eulerian path* đi qua mọi *edge* đúng một lần. *Eulerian cycle* thêm điều kiện quay về điểm đầu. Nguồn gốc là problem Seven Bridges of Königsberg (Euler, 1736). Mọi edge phải nằm trong cùng một component, ngoài ra chỉ cần nhìn degree:

#tbl(("Loại graph", "Eulerian cycle", "Eulerian path"),
  ("Undirected", "mọi degree chẵn", "có đúng 0 hoặc 2 node degree lẻ"),
  ("Directed", "mọi node có in = out", [một node `out - in = 1`, một node `in - out = 1`, còn lại balanced]),
)

Lý do: mỗi lần đi ngang qua một node ta dùng một edge vào và một edge ra, tức hai edge. Chỉ điểm đầu và điểm cuối được phép lẻ.

== Flow và code

Đi greedy có thể kẹt sớm khi còn edge chưa dùng. Hierholzer xử lý bằng cách ghi node vào path *lúc rút lui*: khi kẹt, pop node đó ra, quay về node còn edge và đi thêm một vòng phụ. Vòng phụ được chèn đúng chỗ một cách tự động.

#flow[hierholzer(start)]
+ Chọn start là node lẻ (nếu có). Push vào stack.
+ Top của stack còn edge chưa dùng: đánh dấu edge, push đầu bên kia.
+ Hết edge: pop top của stack vào `path`.
+ Stack rỗng: đảo `path`, kiểm tra độ dài bằng $E + 1$.

```py
def hierholzer(adj, start, E):       # adj[u] chứa các cặp (v, edge_id).
    used = [False] * E
    stack, path = [start], []
    while stack:
        u = stack[-1]
        while adj[u] and used[adj[u][-1][1]]:
            adj[u].pop()             # Bỏ edge đã dùng.
        if adj[u]:
            v, e = adj[u].pop()
            used[e] = True
            stack.append(v)
        else:
            path.append(stack.pop())  # Ghi node lúc rút lui.
    if len(path) != E + 1:
        return None                   # Còn edge không tới được.
    return path[::-1]
```

*Giải thích code.* `edge_id` cần thiết cho undirected graph vì một edge xuất hiện ở cả hai list. Mỗi phần tử list bị pop đúng một lần nên tổng là $O(V + E)$. Kiểm tra độ dài chỉ phát hiện edge không connected, nên vẫn cần kiểm tra điều kiện degree trước.

== Ví dụ từng bước

#let P = ((0, 0), (1.6, 0), (0, 1.6), (1.6, 1.6), (2.7, 0.8))
#let E = ((2,0), (0,1), (1,2), (2,3), (3,1), (1,4), (4,3))
#let eu(n, st) = {
  let es = E.slice(0, n).fold((:), (d, e) => d + ((str(e.at(0)) + "-" + str(e.at(1))): "t"))
  graph(P, E, es: es, state: st, unit: 1.08cm)
}
#figure(panels((1fr, 1fr, 1fr),
  ([Đi 2-0, stack \[2,0\]], eu(1, "c.f..")),
  ([Đi 0-1], eu(2, "fcf..")),
  ([Đi 1-2], eu(3, "ffc..")),
  ([Đi 2-3], eu(4, "fffc.")),
  ([Đi 3-1], eu(5, "fcff.")),
  ([Đi 1-4], eu(6, "ffffc")),
  ([Đi 4-3], eu(7, "fffcf")),
), caption: [Node lẻ là 2 và 3, bắt đầu từ 2. Nét đậm: edge đã dùng.])

Stack lúc này là `[2,0,1,2,3,1,4,3]`. Node 3 hết edge nên mọi node lần lượt được pop. Đảo lại được trail $2 -> 0 -> 1 -> 2 -> 3 -> 1 -> 4 -> 3$, đủ 7 edge.

*Trường hợp kẹt sớm:* hai triangle `0-1-2` và `1-3-4` chung node 1. Đi `0-1-2-0` thì kẹt tại 0 trong khi triangle kia chưa dùng. Pop 0, pop 2, top của stack là 1 còn edge: đi `1-3-4-1`. Kết quả sau khi reverse là `0,1,3,4,1,2,0` (hoặc chiều tương đương tuỳ thứ tự neighbor), vòng phụ nằm đúng tại node 1.

#note("Ứng dụng")[Lộ trình thu gom rác hoặc quét đường, vẽ hình một nét, ghép đoạn DNA trên *de Bruijn graph*.]

= State-space search (puzzle)

== Ý tưởng

Nhiều puzzle không cho sẵn graph, nhưng ta tự định nghĩa được: mỗi *state* là một node, mỗi nước đi hợp lệ là một edge. Graph được sinh *dần* trong lúc search (*implicit graph*), không cần dựng trước. BFS cho solution ít bước nhất.

== Ví dụ: River Crossing puzzle (Wolf, Goat, Cabbage)

Farmer (F) đưa Wolf (W), Goat (G), Cabbage (C) qua sông. Thuyền chở F và tối đa một thứ. Không có F thì Wolf ăn Goat, Goat ăn Cabbage. State là tập những ai còn ở bờ trái. Start là `FWGC`, goal là tập rỗng.

#flow[solve()]
+ Đẩy state đầu vào queue.
+ Pop một state. Nếu là goal, đi ngược `last` để dựng solution.
+ Sinh các nước đi hợp lệ, state nào mới thì ghi `last` và đẩy vào queue.

```py
def legal(left):
    for bank in (left, ALL - left):      # Kiểm tra cả hai bờ.
        if "F" not in bank:
            if {"W", "G"} <= bank or {"G", "C"} <= bank:
                return False
    return True

def moves(left):
    here = left if "F" in left else ALL - left
    for cargo in [None, *(here - {"F"})]:
        group = {"F"} | ({cargo} if cargo else set())
        nxt = left ^ group               # Chuyển group sang bờ kia.
        if legal(nxt):
            yield frozenset(nxt)

def solve(start, goal):
    last = {start: None}
    queue = deque([start])
    while queue:
        s = queue.popleft()
        if s == goal:
            return path_to(last, goal)
        for t in moves(s):
            if t not in last:
                last[t] = s
                queue.append(t)
```

*Giải thích code.* State phải *hashable* (`frozenset`) để làm key. `^` là symmetric difference: ai đang ở bờ trái thì rời đi, ai ở bờ phải thì quay về.

#figure(graph(((0,1),(1.1,1),(2.2,1),(3.3,0),(3.3,2),(4.6,0),(4.6,2),(5.7,1),(6.8,1),(7.9,1)),
  ((0,1),(1,2),(2,3),(2,4),(3,5),(4,6),(5,7),(6,7),(7,8),(8,9)),
  names: ("FWGC","WC","FWC","C","W","FGC","FWG","G","FG","∅"), state: "aaaa.a.aaa",
  es: ("0-1":"t","1-2":"t","2-3":"t","3-5":"t","5-7":"t","7-8":"t","8-9":"t"), unit: 1.6cm, size: 0.6cm),
  caption: [Toàn bộ state graph hợp lệ gồm 10 state. Đường nét đậm là solution 7 lượt.])

#tbl(("Lượt", "Nước đi", "Bờ trái"),
  ("0", "", "FWGC"), ("1", "F chở G sang", "WC"), ("2", "F về một mình", "FWC"), ("3", "F chở W sang", "C"),
  ("4", "F chở G về", "FGC"), ("5", "F chở C sang", "G"), ("6", "F về một mình", "FG"), ("7", "F chở G sang", "∅"),
)

== Khi state space lớn

8-puzzle có 181 440 state tới được, BFS vẫn ổn. 15-puzzle có khoảng $10^13$ state, không lưu hết được.

- *Bidirectional BFS* (chương BFS): search từ cả start lẫn goal, giảm từ khoảng $b^d$ xuống $2 b^(d slash 2)$ node.
- *IDA\*:* DFS có ngưỡng $f = g + h$, tăng ngưỡng dần. Chỉ tốn $O(d)$ memory.

= Tổng kết complexity

== Tốc độ tăng

#let vs = (2, 12, 21, 30, 40)
#let lg(x) = calc.log(x, base: 10)
#figure(chart(vs, (
  ([$V log V$], vs.map(v => lg(v * calc.log(v, base: 2)))),
  ([$V^2$], vs.map(v => lg(v * v))),
  ([$V^3$], vs.map(v => lg(v * v * v))),
  ([$2^V$], vs.map(v => v * lg(2))),
), 16, ((0, "1e0"), (4, "1e4"), (8, "1e8"), (12, "1e12"), (16, "1e16")), xlabel: "V", w: 9cm, h: 4.5cm),
  caption: [Số phép tính theo V (log scale).])

== Chọn algorithm theo kích thước

Ước lượng thô: một máy tính làm khoảng $10^8$ phép đơn giản mỗi giây với code C++ hoặc Rust, Python chậm hơn nhiều lần.

#tbl(("Kích thước", "Cách làm khả thi"),
  ($V <= 20$, "bitmask DP, Held-Karp"),
  ($V <= 500$, "Floyd-Warshall, adjacency matrix"),
  ($V <= 10^4$, [$O(V E)$ như Bellman-Ford (nếu $E$ nhỏ)]),
  ($V, E <= 10^6$, [$O((V + E) log V)$: DFS, BFS, Dijkstra, MST, SCC]),
)

= References

- Cormen, Leiserson, Rivest, Stein. _Introduction to Algorithms._
- Tarjan. _Depth-First Search and Linear Graph Algorithms_, 1972.
- Dijkstra. _A Note on Two Problems in Connexion with Graphs_, 1959.
- Hart, Nilsson, Raphael. _A Formal Basis for the Heuristic Determination of Minimum Cost Paths_, 1968.
- Dinic. _Algorithm for Solution of a Problem of Maximum Flow in a Network with Power Estimation_, 1970.
- Aspvall, Plass, Tarjan. _A Linear-Time Algorithm for Testing the Truth of Certain Quantified Boolean Formulas_, 1979.
