#set document(title: "Tree Theory")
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
  #text(size: 30pt, weight: "bold")[Tree Theory]
  #v(0.4cm)
  #text(size: 13pt)[Lý thuyết, operation flow và pseudocode cho library `tree_theory`.]
  #v(1.2cm)
]
#outline(title: [Mục lục], depth: 2, indent: auto)

= Foundations

== Định nghĩa

*Tree* là một undirected graph connected và không có cycle. Tree có $n$ node thì có đúng $n - 1$ edge, và giữa hai node bất kỳ có đúng một simple path. *Rooted tree* chọn một node làm root, từ đó xác định quan hệ parent và child.

#table(columns: (auto, 1fr), align: (left, left),
  [Term], [Ý nghĩa],
  [Root], [Node duy nhất không có parent.],
  [Leaf], [Node không có child.],
  [Internal node], [Node có ít nhất một child.],
  [Depth], [Số edge từ root đến node.],
  [Height], [Số edge trên path dài nhất từ node xuống leaf.],
  [Subtree], [Một node cùng toàn bộ descendant của nó.],
  [Degree], [Số child của một node.],
)

Binary tree có height $h$ chứa nhiều nhất $2^(h+1) - 1$ node. Vì vậy binary tree gồm $n$ node có height ít nhất $floor(log_2 n)$ và nhiều nhất $n - 1$. Hầu hết operation trên tree đi theo một path từ root xuống, nên chi phí phụ thuộc vào height.

*Vì sao có đúng $n - 1$ edge.* Trong rooted tree, mỗi node trừ root có đúng một edge nối lên parent, và mỗi edge được đếm đúng một lần theo cách đó. Vì vậy thêm một edge bất kỳ vào tree sẽ tạo cycle, còn bỏ một edge sẽ làm tree tách thành hai phần.

*Recursion trên tree.* Một tree gồm root và các subtree, mỗi subtree lại là một tree. Vì định nghĩa mang tính recursive, hầu hết hàm trên tree có cùng khung: xử lý trường hợp rỗng, gọi recursive trên child, rồi gộp kết quả. Tính đúng được chứng minh bằng *structural induction*: đúng với tree rỗng, và nếu đúng với các subtree thì đúng với cả tree.

```python
def size(node):
    if node is None:
        return 0
    return 1 + size(node.left) + size(node.right)

def height(node):                  # Tree rỗng có height -1, leaf có height 0.
    if node is None:
        return -1
    return 1 + max(height(node.left), height(node.right))
```

== Cách đọc pseudocode

Pseudocode dùng cú pháp gần giống Python. Mỗi operation được trình bày theo bốn phần: ý tưởng, *flow* từng bước, code và ví dụ. Nhiều hàm recursive trả về root mới của subtree, và caller gán lại kết quả đó. Cách này giúp xử lý trường hợp subtree bị thay root mà không cần con trỏ `parent`.

== Traversal

#tree(
  N("A", N("B", N("D"), N("E")), N("C", E, N("F"))),
  [Binary tree dùng cho ví dụ traversal.],
)

#table(columns: (auto, auto, auto, 1fr), align: left,
  [Traversal], [Thứ tự], [Kết quả], [Ứng dụng],
  [Preorder], [Node, left, right.], [A B D E C F], [Copy, serialize tree.],
  [Inorder], [Left, node, right.], [D B E A C F], [Đọc BST theo thứ tự tăng.],
  [Postorder], [Left, right, node.], [D E B F C A], [Free memory, tính size.],
  [Level order], [Từng level.], [A B C D E F], [BFS, tìm depth nhỏ nhất.],
)

*Cách nhớ.* Ba traversal đầu đều là DFS và đi cùng một đường quanh tree. Chúng chỉ khác nhau ở *thời điểm visit*: trước khi vào left (preorder), giữa left và right (inorder), hay sau cả hai (postorder).

- Preorder visit parent trước child, nên đọc lại chuỗi này là dựng lại được tree từ trên xuống. Khi serialize cần ghi cả vị trí rỗng, nếu không nhiều tree khác nhau cho cùng một chuỗi.
- Postorder visit child trước parent, nên an toàn khi free memory và khi giá trị của parent phụ thuộc child.
- Inorder chỉ có nghĩa tự nhiên với binary tree.

=== Inorder recursive và iterative

```python
def inorder(node):
    if node is None:
        return
    inorder(node.left)
    visit(node)
    inorder(node.right)

def inorder_iter(root):
    stack, cur = [], root
    while cur or stack:
        while cur:                 # Đi hết left branch.
            stack.append(cur)
            cur = cur.left
        cur = stack.pop()          # Node nhỏ nhất chưa visit.
        visit(cur)
        cur = cur.right            # Chuyển sang right subtree.
```

Bản iterative dùng `stack` để thay cho call stack. Trace trên hình:

#table(columns: (auto, auto, auto), align: left,
  [Bước], [Stack sau bước (bottom → top)], [Visit],
  [Push A, B, D], [A B D], [],
  [Pop D], [A B], [D],
  [Pop B, sang E], [A], [B],
  [Push E rồi pop], [A], [E],
  [Pop A, sang C], [rỗng], [A],
  [Push C rồi pop, sang F], [rỗng], [C],
  [Push F rồi pop], [rỗng], [F],
)

*Giải thích flow của bản iterative.* Vòng `while` trong đẩy `cur` cùng toàn bộ left branch lên stack, vì tất cả phải chờ left subtree xong. Top của stack lúc này không còn left chưa xử lý, nên pop ra và visit. Sau đó left subtree và chính node đã xong, chỉ còn right subtree, nên `cur = cur.right` và lặp lại.

*Invariant:* mỗi node trên stack đã xử lý (hoặc đang xử lý) left subtree nhưng chưa được visit. Mỗi node được push và pop đúng một lần, nên time là $O(n)$ và stack không quá $h + 1$ phần tử.

=== Level order

```python
def level_order(root):
    queue = Queue([root] if root else [])
    while queue:
        node = queue.pop_front()
        visit(node)
        for child in (node.left, node.right):
            if child:
                queue.push_back(child)
```

Queue hoạt động theo FIFO, nên mọi node ở depth $d$ được lấy ra trước node ở depth $d + 1$. Mọi traversal chạy trong $O(n)$. DFS dùng $O(h)$ memory, còn BFS dùng $O(w)$ với $w$ là width lớn nhất.

= Binary Tree

== Khái niệm

*Binary tree* là rooted tree mà mỗi node có nhiều nhất 2 child, được phân biệt là *left* và *right*. Vị trí có ý nghĩa: node chỉ có left child khác với node chỉ có right child. Binary tree không đặt điều kiện nào lên key. BST, heap và Red-Black tree là binary tree cộng thêm invariant.

*Các loại binary tree.* Tên gọi nói về hình dạng, và hình dạng quyết định height.

#table(columns: (auto, 1fr),
  [Loại], [Đặc điểm],
  [Full], [Mỗi node có 0 hoặc 2 child.],
  [Complete], [Mọi level đầy, trừ level cuối được lấp từ trái sang. Đây là hình dạng của binary heap.],
  [Perfect], [Mọi internal node có 2 child và mọi leaf cùng depth. Có $2^(h+1) - 1$ node.],
  [Balanced], [Height là $O(log n)$. Định nghĩa cụ thể tuỳ cấu trúc (AVL, Red-Black).],
  [Degenerate], [Mỗi internal node chỉ có 1 child, tree thành linked list với $h = n - 1$.],
)

*Các tính chất hay dùng.*

- Level $d$ có nhiều nhất $2^d$ node, nên tree height $h$ có nhiều nhất $2^(h+1) - 1$ node.
- Gọi $n_0$ là số leaf và $n_2$ là số node có 2 child, ta có $n_0 = n_2 + 1$. Chứng minh: số edge là $n - 1 = n_1 + 2 n_2$, còn $n = n_0 + n_1 + n_2$.
- Có $n + 1$ vị trí child rỗng trong tree $n$ node.

== Representation

*Linked:* mỗi node giữ hai pointer. Hợp với mọi hình dạng. *Array:* đặt root ở index 0, node `i` có left ở `2i + 1`, right ở `2i + 2`, parent ở `(i - 1) // 2`. Không tốn pointer, nhưng chỉ tiết kiệm khi tree complete.

```python
class Node:
    def __init__(self, key, left=None, right=None):
        self.key, self.left, self.right = key, left, right
```

== Insert theo level

Không có thứ tự key, nên cách tự nhiên để giữ tree complete là đặt node mới vào vị trí rỗng đầu tiên theo level order.

#flow([insert_level(root, key)],
  [Tree rỗng: node mới là root.],
  [BFS từ root.],
  [Gặp node thiếu left hoặc right thì gắn node mới vào đó và dừng.],
)

```python
def insert_level(root, key):
    if root is None:
        return Node(key)
    queue = deque([root])
    while queue:
        node = queue.popleft()
        if node.left is None:
            node.left = Node(key)
            return root
        if node.right is None:
            node.right = Node(key)
            return root
        queue.append(node.left)
        queue.append(node.right)
```

#pair(
  N("1", N("2", N("4"), N("5")), N("3")),
  N("1", N("2", N("4"), N("5")), N("3", N("6", h: true), E)),
  [Insert 6: vị trí rỗng đầu tiên là left của node 3.],
)

== Delete

Xóa một node ở giữa sẽ để lại lỗ. Cách đơn giản: chép key của node *sâu nhất* (node cuối theo level order) vào node cần xóa, rồi gỡ node sâu nhất.

```python
def delete_key(root, key):
    order, queue = [], deque([(root, None)] if root else [])
    while queue:
        node, parent = queue.popleft()
        order.append((node, parent))
        for child in (node.left, node.right):
            if child:
                queue.append((child, node))
    target = next((n for n, _ in order if n.key == key), None)
    if target is None:
        return root
    last, parent = order[-1]
    target.key = last.key
    if parent is None:
        return None                 # Tree chỉ còn root.
    if parent.right is last:
        parent.right = None
    else:
        parent.left = None
    return root
```

#pair(
  N("1", N("2", h: true, N("4"), N("5")), N("3", N("6", h: true), E)),
  N("1", N("6", h: true, N("4"), N("5")), N("3")),
  [Delete 2: node sâu nhất là 6 được chép lên.],
)

== Lowest common ancestor và diameter

*LCA* của `p` và `q` là node sâu nhất có cả hai trong subtree của nó. Nếu `p` và `q` được tìm thấy ở hai phía của một node thì node đó là LCA.

```python
def lca(node, p, q):              # Giả sử p và q đều có trong tree.
    if node is None or node.key in (p, q):
        return node
    left = lca(node.left, p, q)
    right = lca(node.right, p, q)
    if left and right:
        return node               # Mỗi phía chứa một key.
    return left or right
```

*Diameter* là số edge trên path dài nhất giữa hai node bất kỳ. Path dài nhất đi qua node `x` làm điểm cao nhất có độ dài bằng tổng depth hai branch, nên chỉ cần một lượt postorder.

```python
def diameter(root):
    best = 0
    def depth(node):              # Số node trên branch dài nhất.
        nonlocal best
        if node is None:
            return 0
        a, b = depth(node.left), depth(node.right)
        best = max(best, a + b)
        return 1 + max(a, b)
    depth(root)
    return best
```

== Dựng lại tree

Một traversal đơn lẻ không xác định được tree. *Preorder cộng inorder* (key không trùng) thì đủ: phần tử đầu của preorder là root, vị trí của nó trong inorder chia phần còn lại thành left và right.

```python
def build(preorder, inorder):
    pos = {k: i for i, k in enumerate(inorder)}
    it = iter(preorder)
    def make(lo, hi):             # Đoạn inorder [lo, hi].
        if lo > hi:
            return None
        node = Node(next(it))
        m = pos[node.key]
        node.left = make(lo, m - 1)      # Left phải được dựng trước.
        node.right = make(m + 1, hi)
        return node
    return make(0, len(inorder) - 1)
```

Ví dụ preorder `A B D E C F` và inorder `D B E A C F`: root là `A`, left subtree gồm `D B E`, right subtree gồm `C F`. Lặp lại cho từng phần sẽ được đúng tree ở mục Traversal.

*Serialize:* preorder có đánh dấu vị trí rỗng cũng đủ để dựng lại, kể cả khi key trùng.

```python
def serialize(node, out):
    if node is None:
        out.append(None)
        return out
    out.append(node.key)
    serialize(node.left, out)
    serialize(node.right, out)
    return out

def deserialize(values):
    it = iter(values)
    def make():
        key = next(it)
        if key is None:
            return None
        left = make()
        return Node(key, left, make())
    return make()
```

#table(columns: (1fr, 1fr, 1fr), align: center,
  [Operation], [Time], [Memory phụ],
  [Insert, delete theo level], [$O(n)$], [$O(w)$],
  [LCA, diameter, serialize], [$O(n)$], [$O(h)$],
  [Build từ hai traversal], [$O(n)$], [$O(n)$],
)

= Binary Search Tree (BST)

== Invariant

Với mọi node $x$, mọi key trong left subtree nhỏ hơn $x$ và mọi key trong right subtree lớn hơn $x$. Điều kiện áp dụng cho *cả subtree*, không chỉ hai child trực tiếp. Tài liệu giả sử key không trùng nhau.

```rust
struct Node<K, V> {
    key: K,
    value: V,
    left: Option<Box<Node<K, V>>>,
    right: Option<Box<Node<K, V>>>,
}
```

*Vì sao phải là cả subtree.* Xét root 8, left child 3, và 3 có right child 9. Từng cặp parent-child đều hợp lệ ($3 < 8$, $9 > 3$) nhưng 9 nằm bên trái 8. Search 9 sẽ đi sang phải từ 8 và không bao giờ tìm thấy. Muốn kiểm tra đúng, phải truyền khoảng cho phép xuống dưới:

```python
def is_bst(node, lo=-INF, hi=INF):
    if node is None:
        return True
    if not lo < node.key < hi:
        return False
    return (is_bst(node.left, lo, node.key)        # Upper bound mới.
            and is_bst(node.right, node.key, hi))  # Lower bound mới.
```

*Hệ quả của invariant:* inorder traversal của BST cho key theo thứ tự tăng dần. Đây là điểm BST hơn hash table: lấy được min, max, predecessor, successor và range.

*Đọc struct.* `Option` biểu diễn child có thể rỗng. `Box` đặt child trên heap, vì một struct không thể chứa trực tiếp chính nó (kích thước sẽ vô hạn).

== Search

#flow([search(key)],
  [Bắt đầu tại root.],
  [Nếu node rỗng thì key không tồn tại.],
  [Nếu `key` bằng `node.key` thì trả về node.],
  [Nếu `key` nhỏ hơn thì sang left, ngược lại sang right. Quay lại bước 2.],
)

```python
def search(node, key):
    while node and node.key != key:
        node = node.left if key < node.key else node.right
    return node
```

#tree(
  N("8", h: true,
    N("3", h: true, N("1"), N("6", h: true, N("4"), N("7", h: true))),
    N("10", E, N("14", N("13"), E))),
  [Search 7 đi theo path 8 → 3 → 6 → 7.],
)

Mỗi phép so sánh loại bỏ cả một subtree. Đó là lý do search chỉ tốn $O(h)$.

*Giải thích code.* Điều kiện `while node and node.key != key` dừng khi hết tree hoặc đã tìm thấy, nên một câu `return node` đủ cho cả hai trường hợp. Invariant của vòng lặp: nếu `key` có trong tree thì nó nằm trong subtree đang đứng.

*Floor và min.* Cùng cách đi xuống cho phép tìm key lớn nhất không vượt quá `x`:

```python
def floor(node, x):
    best = None
    while node:
        if node.key <= x:
            best = node          # Ứng viên, thử tìm lớn hơn bên phải.
            node = node.right
        else:
            node = node.left
    return best

def min_node(node):
    while node.left:
        node = node.left
    return node
```

== Insert

#flow([insert(key)],
  [Đi xuống giống search.],
  [Gặp vị trí rỗng thì tạo node mới tại đó. Node mới luôn là leaf.],
  [Khi recursion quay về, mỗi parent gán lại child bằng giá trị trả về.],
  [Nếu key đã tồn tại thì không tạo node (hoặc ghi đè value).],
)

```python
def insert(node, key):
    if node is None:
        return Node(key)
    if key < node.key:
        node.left = insert(node.left, key)
    elif key > node.key:
        node.right = insert(node.right, key)
    return node
```

Ví dụ insert 5: so sánh với 8 (sang left), 3 (sang right), 6 (sang left), 4 (sang right). Vị trí rỗng nên 5 trở thành right child của 4.

#tree(
  N("8", N("3", N("1"), N("6", N("4", E, N("5", h: true)), N("7"))),
    N("10", E, N("14", N("13"), E))),
  [BST sau khi insert 5.],
)

*Vì sao viết `node.left = insert(node.left, key)`.* Khi child đang rỗng, lời gọi trả về node mới và phép gán này chính là bước nối node vào tree. Khi child không rỗng, hàm trả lại đúng child cũ nên không có gì đổi. Lời gọi ngoài cùng cũng phải gán lại: `root = insert(root, key)`.

*Thứ tự insert quyết định hình dạng.* Insert 4, 2, 6, 1, 3, 5, 7 cho tree perfect height 2. Insert 1, 2, 3, 4, 5, 6, 7 cho chuỗi height 6, dù tập key giống hệt.

== Delete

#flow([delete(key)],
  [Search đến node chứa key.],
  [Node là leaf: trả về rỗng để parent bỏ liên kết.],
  [Node có một child: trả về child đó để nối thẳng vào parent.],
  [Node có hai child: tìm *successor* (node trái nhất của right subtree), chép key lên, rồi delete successor trong right subtree.],
)

```python
def delete(node, key):
    if node is None:
        return None
    if key < node.key:
        node.left = delete(node.left, key)
    elif key > node.key:
        node.right = delete(node.right, key)
    else:
        if node.left is None:
            return node.right      # Gồm cả trường hợp leaf.
        if node.right is None:
            return node.left
        succ = min_node(node.right)
        node.key = succ.key
        node.right = delete(node.right, succ.key)
    return node
```

Successor là key nhỏ nhất lớn hơn node bị xóa, nên đưa nó lên vẫn giữ invariant. Successor không có left child, vì vậy lần delete thứ hai rơi vào trường hợp đơn giản.

#pair(
  N("8", N("3", h: true, N("1"), N("6", N("4", h: true), N("7"))), N("10")),
  N("8", N("4", h: true, N("1"), N("6", E, N("7"))), N("10")),
  [Delete 3 (hai child): successor 4 được đưa lên. Hình đã lược bớt right subtree.],
)

*Giải thích từng trường hợp.* Hai câu `if` đầu trong branch `else` xử lý cả leaf và node một child. Với leaf, `node.left` là `None` nên trả `node.right`, cũng là `None`. Với node một child, cả subtree của child nằm cùng một phía so với parent nên nối thẳng lên vẫn đúng invariant.

*Predecessor hay successor.* Dùng predecessor (node phải nhất của left subtree) cũng đúng. Nếu luôn chọn một phía qua rất nhiều lần delete, tree có xu hướng lệch, nên có thể chọn luân phiên. Với Rust hoặc C++, khi node chứa value thì phải chuyển cả value chứ không chỉ key.

== Rotation và complexity

Rotation đổi quan hệ parent và child mà không đổi thứ tự inorder. Đây là nền tảng của AVL và Red-Black tree.

```python
def rotate_right(y):
    x = y.left
    y.left = x.right     # Subtree B đổi parent.
    x.right = y
    return x             # x là root mới của subtree.
```

#pair(
  N("y", h: true, N("x", N("A"), N("B")), N("C")),
  N("x", h: true, N("A"), N("y", N("B"), N("C"))),
  [Right rotation. Thứ tự inorder luôn là A x B y C.],
)

*Left rotation* là phép ngược, dùng khi subtree bên phải quá cao.

```python
def rotate_left(x):
    y = x.right
    x.right = y.left     # Subtree B đổi parent.
    y.left = x
    return y
```

*Vì sao inorder không đổi.* Trước và sau, $B$ chứa các key nằm giữa $x$ và $y$. Chỉ có ba liên kết thay đổi nên rotation tốn $O(1)$. Mỗi right rotation đưa $A$ lên một level và đẩy $C$ xuống một level, đó là cách self-balancing tree sửa độ lệch.

*Average case.* Nếu $n$ key khác nhau được insert theo thứ tự random, average depth của node khoảng $2 ln n approx 1.39 log_2 n$. Kết quả này không còn đúng khi dữ liệu đến theo thứ tự, ví dụ ID tăng dần hay timestamp.

#table(columns: (1fr, 1fr, 1fr), align: center,
  [Operation], [Average], [Worst case],
  [Search, insert, delete], [$O(log n)$], [$O(n)$],
  [Traversal], [$O(n)$], [$O(n)$],
)

#note("Degenerate tree")[Insert dãy đã sorted làm BST trở thành linked list. Self-balancing tree giữ height $O(log n)$ bằng rotation.]

= Red-Black Tree

== Ý tưởng và invariant

Red-Black tree là BST self-balancing. Mỗi node có thêm một bit màu, đỏ hoặc đen, và tuân theo 5 quy tắc:

+ Mỗi node là đỏ hoặc đen.
+ Root màu đen.
+ Mọi leaf rỗng (NIL) màu đen.
+ Node đỏ không có child đỏ.
+ Với mọi node, mọi path từ nó xuống NIL đi qua cùng số node đen.

Số node đen trên path từ $x$ xuống NIL, không tính $x$, gọi là *black-height* $"bh"(x)$. Các hình bên dưới không vẽ NIL.

#tree(
  N("20", c: "b", N("10", c: "r", N("5", c: "b", N("1", c: "r"), E), N("15", c: "b")), N("30", c: "b", N("25", c: "r"), E)),
  [Một Red-Black tree hợp lệ. Mọi path từ root xuống NIL có 2 node đen.],
)

== Vì sao height là $O(log n)$

Subtree gốc $x$ có ít nhất $2^("bh"(x)) - 1$ node (induction theo height). Trên path từ root xuống không có hai node đỏ liền nhau, nên ít nhất một nửa là đen: $"bh"("root") >= h slash 2$. Suy ra $n >= 2^(h slash 2) - 1$, tức $h <= 2 log_2 (n+1)$. Path dài nhất không quá 2 lần path ngắn nhất.

*Liên hệ với B-tree.* Gộp mỗi node đỏ vào parent đen của nó, ta được B-tree với $t = 2$ (2-3-4 tree). Recolor tương ứng với split node, black-height tương ứng với height của B-tree.

== Cấu trúc và rotation

Code dùng một node *sentinel* `nil` màu đen cho mọi vị trí rỗng và lưu pointer `parent`.

```python
class Node:
    def __init__(self, key=None, color="B"):
        self.key, self.color = key, color
        self.left = self.right = self.parent = None
```

```python
class RBTree:
    def __init__(self):
        self.nil = Node()                 # Sentinel màu đen thay cho None.
        self.root = self.nil

    def rotate_left(self, x):
        y = x.right
        x.right = y.left                  # Subtree giữa đổi parent.
        if y.left is not self.nil:
            y.left.parent = x
        self.transplant(x, y)             # y thế chỗ x.
        y.left = x
        x.parent = y

    def rotate_right(self, x):
        y = x.left
        x.left = y.right
        if y.right is not self.nil:
            y.right.parent = x
        self.transplant(x, y)
        y.right = x
        x.parent = y

    def transplant(self, u, v):           # Nối v vào vị trí của u.
        if u.parent is None:
            self.root = v
        elif u is u.parent.left:
            u.parent.left = v
        else:
            u.parent.right = v
        v.parent = u.parent
```

Search giống hệt BST (dừng khi gặp `nil`), màu không ảnh hưởng.

== Insert

Node mới được tô *đỏ* để không làm đổi black-height. Vi phạm duy nhất có thể xảy ra là đỏ nối đỏ (hoặc root đỏ). Gọi $z$ là node đang vi phạm, $p$ là parent, $g$ là grandparent, $u$ là uncle.

#flow([insert_fixup(z)],
  [*Case 1*, $u$ đỏ: tô $p$, $u$ đen và $g$ đỏ. Vi phạm có thể chuyển lên $g$, lặp lại với $z = g$.],
  [*Case 2*, $u$ đen và $z$ tạo hình zig-zag với $p$, $g$: rotate tại $p$ để thành thẳng hàng.],
  [*Case 3*, $u$ đen và thẳng hàng: tô $p$ đen, $g$ đỏ, rotate tại $g$. Kết thúc.],
  [Cuối cùng tô root đen.],
)

```python
    def insert(self, key):
        parent, cur = None, self.root
        while cur is not self.nil:        # Đi xuống như BST.
            if key == cur.key:
                return
            parent = cur
            cur = cur.left if key < cur.key else cur.right
        z = Node(key, "R")                # Node mới luôn đỏ.
        z.left = z.right = self.nil
        z.parent = parent
        if parent is None:
            self.root = z
        elif key < parent.key:
            parent.left = z
        else:
            parent.right = z
        self.insert_fixup(z)

    def insert_fixup(self, z):
        while z.parent and z.parent.color == "R":
            p, g = z.parent, z.parent.parent
            left = p is g.left            # Hai phía đối xứng.
            uncle = g.right if left else g.left
            if uncle.color == "R":        # Case 1: recolor.
                p.color = uncle.color = "B"
                g.color = "R"
                z = g
                continue
            if z is (p.right if left else p.left):   # Case 2: zig-zag.
                z = p
                self.rotate_left(z) if left else self.rotate_right(z)
            z.parent.color = "B"                     # Case 3: thẳng hàng.
            g.color = "R"
            self.rotate_right(g) if left else self.rotate_left(g)
        self.root.color = "B"
```

*Giải thích code.* Biến `left` cho biết $p$ nằm bên trái hay phải $g$, nhờ đó một đoạn code xử lý cả hai phía đối xứng. Case 1 chỉ đổi màu và leo lên 2 level. Case 2 và 3 tốn tối đa 2 rotation rồi dừng.

=== Ví dụ: ba case

#pair(
  N("10", c: "b", E, N("20", c: "r", E, N("30", c: "r"))),
  N("20", c: "b", N("10", c: "r"), N("30", c: "r")),
  [Case 3: insert 30 sau 10, 20. Left rotate tại 10.],
)

#pair(
  N("10", c: "b", E, N("30", c: "r", N("20", c: "r"), E)),
  N("10", c: "b", E, N("20", c: "r", E, N("30", c: "r"))),
  [Case 2: insert 20 sau 10, 30. Right rotate tại 30, sau đó áp dụng case 3.],
)

#pair(
  N("20", c: "b", N("10", c: "r", E, N("15", c: "r")), N("30", c: "r")),
  N("20", c: "b", N("10", c: "b", E, N("15", c: "r")), N("30", c: "b")),
  [Case 1: insert 15. Uncle 30 đỏ nên chỉ recolor. Root được tô đen lại.],
)

== Delete

Delete bắt đầu như BST. Màu bị mất khỏi tree là màu của node bị gỡ (hoặc của successor). Mất node đỏ không vi phạm gì. Mất node *đen* làm các path qua vị trí đó thiếu 1 node đen. Ta coi node $x$ thế chỗ đang mang "thêm một lần đen" và tìm cách trả nợ. Gọi $w$ là sibling của $x$.

```python
    def delete(self, key):
        z = self.root
        while z is not self.nil and z.key != key:
            z = z.left if key < z.key else z.right
        if z is self.nil:
            return
        removed = z.color                 # Màu bị mất khỏi tree.
        if z.left is self.nil:
            x = z.right
            self.transplant(z, x)
        elif z.right is self.nil:
            x = z.left
            self.transplant(z, x)
        else:
            y = z.right                   # y là successor.
            while y.left is not self.nil:
                y = y.left
            removed = y.color
            x = y.right
            if y.parent is z:
                x.parent = y              # x có thể là nil.
            else:
                self.transplant(y, x)
                y.right = z.right
                y.right.parent = y
            self.transplant(z, y)
            y.left = z.left
            y.left.parent = y
            y.color = z.color             # y mặc màu của z.
        if removed == "B":
            self.delete_fixup(x)
```

*Giải thích `delete`.* Khi có hai child, successor `y` được chuyển vào vị trí của `z` và nhận màu của `z`, nên ở đó không có gì thay đổi. Chỗ thật sự mất một node là vị trí cũ của `y`, do đó `removed = y.color`.

#flow([delete_fixup(x)],
  [*Case 1*, $w$ đỏ: đổi màu $w$ và parent, rotate tại parent. Sibling mới là đen, chuyển sang case 2, 3 hoặc 4.],
  [*Case 2*, $w$ đen, hai child của $w$ đen: tô $w$ đỏ, đẩy phần "đen thêm" lên parent.],
  [*Case 3*, child gần của $w$ đỏ, child xa đen: rotate tại $w$ để thành case 4.],
  [*Case 4*, child xa của $w$ đỏ: $w$ lấy màu parent, parent và child xa thành đen, rotate tại parent. Kết thúc.],
)

```python
    def delete_fixup(self, x):
        while x is not self.root and x.color == "B":
            p = x.parent
            left = x is p.left
            w = p.right if left else p.left          # Sibling.
            if w.color == "R":                       # Case 1.
                w.color, p.color = "B", "R"
                self.rotate_left(p) if left else self.rotate_right(p)
                w = p.right if left else p.left
            near = w.left if left else w.right
            far = w.right if left else w.left
            if near.color == "B" and far.color == "B":   # Case 2.
                w.color = "R"
                x = p
                continue
            if far.color == "B":                     # Case 3.
                near.color, w.color = "B", "R"
                self.rotate_right(w) if left else self.rotate_left(w)
                w = p.right if left else p.left
                far = w.right if left else w.left
            w.color, p.color = p.color, "B"          # Case 4.
            far.color = "B"
            self.rotate_left(p) if left else self.rotate_right(p)
            x = self.root
        x.color = "B"
```

Vòng lặp dừng khi $x$ là root hoặc đỏ. Tô $x$ đen là trả xong nợ.

=== Ví dụ: các delete case

#pair(
  N("9", c: "b", N("3", c: "r", N("1", c: "b"), N("4", c: "b", h: true)), N("12", c: "r", N("10", c: "b"), N("19", c: "b", N("16", c: "r"), E))),
  N("9", c: "b", N("3", c: "b", N("1", c: "r"), E), N("12", c: "r", N("10", c: "b"), N("19", c: "b", N("16", c: "r"), E))),
  [Delete 4, case 2: sibling 1 thành đỏ, parent 3 đang đỏ nên tô đen là xong.],
)

#pair(
  N("12", c: "b", N("10", c: "r", N("6", c: "b", N("5", c: "r"), E), N("11", c: "b")), N("16", c: "b")),
  N("10", c: "b", N("6", c: "b", N("5", c: "r"), E), N("12", c: "b", N("11", c: "r"), E)),
  [Delete 16, case 1 rồi case 2: sibling đỏ được rotate lên trước.],
)

#pair(
  N("16", c: "b", N("1", c: "b", E, N("3", c: "r")), N("17", c: "b")),
  N("3", c: "b", N("1", c: "b"), N("16", c: "b")),
  [Delete 17, case 3 rồi case 4.],
)

#pair(
  N("9", c: "b", N("5", c: "b", N("4", c: "r"), E), N("10", c: "b")),
  N("5", c: "b", N("4", c: "b"), N("10", c: "b")),
  [Delete 9, case 4: successor 10 thế chỗ 9, thiếu hụt ở vị trí cũ của 10.],
)

== Complexity và so sánh

Search, insert, delete đều $O(log n)$. Insert cần tối đa 2 rotation, delete tối đa 3. Recolor có thể lan đến root nhưng amortized là $O(1)$.

#table(columns: (auto, 1fr, 1fr),
  [], [Red-Black], [AVL],
  [Balance], [lỏng hơn, $h <= 2 log_2 (n+1)$], [chặt hơn, $h approx 1.44 log_2 n$],
  [Search], [chậm hơn một chút], [nhanh hơn],
  [Rotation khi delete], [tối đa 3], [có thể $O(log n)$],
  [Dùng ở], [`std::map` (C++), `TreeMap` (Java), Linux kernel], [workload đọc nhiều],
)

= B-tree

== Ý tưởng và invariant

B-tree là multiway search tree self-balancing. Một node chứa nhiều key để vừa một disk page, nhờ đó giảm số lần đọc disk. Với *minimum degree* $t >= 2$ (theo CLRS):

- Mỗi node có nhiều nhất $2t - 1$ key.
- Mỗi node khác root có ít nhất $t - 1$ key.
- Internal node có $k$ key thì có $k + 1$ child.
- Child thứ $i$ chứa các key nằm giữa key $i - 1$ và key $i$.
- Mọi leaf nằm cùng một depth.

Height thỏa $h <= log_t ((n+1)/2)$. Mọi ví dụ dưới đây dùng $t = 2$, tức mỗi node có 1 đến 3 key.

*Vì sao cần multiway.* Đọc một disk page tốn thời gian hơn rất nhiều so với so sánh trong RAM, và một lần đọc lấy về cả page. BST đặt một key mỗi node nên mỗi level có thể là một lần đọc. B-tree nhét hàng trăm key vào một page: với khoảng 500 child mỗi node, ba level đã chứa được hơn $10^8$ key.

*Vì sao height thấp.* Root có ít nhất 1 key, các node khác ít nhất $t - 1$ key. Level $d >= 1$ có ít nhất $2 t^(d-1)$ node, nên $n >= 2 t^h - 1$. Từ đó suy ra upper bound của $h$. Yêu cầu "nửa đầy" là thứ ngăn tree degenerate, còn giới hạn $2t - 1$ cho đúng một full node tách được thành hai node $t - 1$ key cộng một median.

== Search

#flow([search(key)],
  [Tại node, binary search vị trí `i` đầu tiên có `keys[i] >= key`.],
  [Nếu `keys[i] == key` thì tìm thấy.],
  [Nếu node là leaf thì key không tồn tại.],
  [Đi xuống `children[i]` và lặp lại.],
)

```python
def search(node, key):
    i = lower_bound(node.keys, key)
    if i < len(node.keys) and node.keys[i] == key:
        return node, i
    if node.is_leaf:
        return None
    return search(node.children[i], key)
```

*Giải thích code.* `lower_bound` trả về số key nhỏ hơn `key`, cũng chính là index của child cần đi xuống. Ví dụ node `20 | 40`: search 30 cho `i = 1`, tức child nằm giữa 20 và 40. Binary search trong node tốn $O(log t)$, nên tổng số phép so sánh là $O(log t dot log_t n) = O(log n)$.

== Insert

Key mới luôn được đặt vào leaf. Để không phải quay ngược lên, ta *preemptive split*: mọi node full gặp trên path đi xuống được split trước.

#flow([insert(key)],
  [Nếu root full thì tạo root mới, root cũ thành child, rồi split. Đây là lúc duy nhất height tăng.],
  [Tại internal node, chọn child cần đi xuống.],
  [Nếu child đó full thì split: median đi lên parent. So sánh lại key với median để chọn nửa đúng.],
  [Đi xuống child (lúc này chắc chắn còn chỗ).],
  [Tại leaf, chèn key đúng vị trí sorted.],
)

```python
def insert(tree, key):
    if len(tree.root.keys) == 2*t - 1:
        new_root = Node(is_leaf=False)
        new_root.children = [tree.root]
        split_child(new_root, 0)
        tree.root = new_root
    insert_nonfull(tree.root, key)

def insert_nonfull(node, key):
    i = lower_bound(node.keys, key)
    if node.is_leaf:
        node.keys.insert(i, key)
        return
    if len(node.children[i].keys) == 2*t - 1:
        split_child(node, i)
        if key > node.keys[i]:      # Median vừa đi lên.
            i += 1
    insert_nonfull(node.children[i], key)

def split_child(parent, i):
    full = parent.children[i]
    right = Node(is_leaf=full.is_leaf)
    median = full.keys[t - 1]
    right.keys = full.keys[t:]
    full.keys = full.keys[:t - 1]
    if not full.is_leaf:
        right.children = full.children[t:]
        full.children = full.children[:t]
    parent.keys.insert(i, median)
    parent.children.insert(i + 1, right)
```

*Giải thích `split_child`.* Child full có $2t - 1$ key, chia làm ba phần: $t - 1$ key đầu ở lại, key ở vị trí `t - 1` là median đi lên, $t - 1$ key cuối sang node mới. Nếu là internal node thì $2t$ child cũng chia đôi, mỗi bên $t$. Parent chắc chắn còn chỗ để nhận median vì ta đã split nó trước khi đi qua.

*Trade-off.* Preemptive split chỉ cần một lượt đi xuống, thuận lợi cho việc lock theo page khi có nhiều thread. Đổi lại, đôi khi nó split một node mà thật ra chưa cần.

=== Ví dụ: build từ tree rỗng

Insert 10, 20, 30 vào cùng một leaf. Khi insert 40, root full nên được split trước.

#pair(
  N("10 | 20 | 30", h: true),
  N("20", h: true, N("10"), N("30 | 40")),
  [Insert 40: median 20 trở thành root mới.],
)

Insert 50 vào leaf `30|40`. Khi insert 60, leaf `30|40|50` full nên 40 đi lên.

#pair(
  N("20", N("10"), N("30 | 40 | 50", h: true)),
  N("20 | 40", h: true, N("10"), N("30"), N("50 | 60")),
  [Insert 60: split leaf rồi chèn vào nửa phải.],
)

== Delete

Delete khó hơn insert vì node có thể thiếu key. Quy tắc: *trước khi đi xuống một child, bảo đảm child có ít nhất $t$ key*. Khi đó việc bỏ một key không vi phạm invariant.

#flow([delete(key)],
  [Key ở leaf: xóa trực tiếp.],
  [Key ở internal node, left child có ít nhất $t$ key: thay bằng *predecessor*, rồi delete predecessor trong left child.],
  [Ngược lại, right child có ít nhất $t$ key: thay bằng *successor* tương tự.],
  [Cả hai child có $t - 1$ key: *merge* left, key và right thành một node, rồi delete trong node đó.],
  [Key không ở node hiện tại và child cần đi có $t - 1$ key: *borrow* từ sibling dư key (rotate qua parent), nếu không được thì *merge* với sibling.],
  [Sau cùng, nếu root không còn key thì child duy nhất thành root. Height giảm.],
)

```python
def delete(node, key):
    i = lower_bound(node.keys, key)
    found = i < len(node.keys) and node.keys[i] == key
    if node.is_leaf:
        if found:
            node.keys.pop(i)
        return
    if found:
        left, right = node.children[i], node.children[i + 1]
        if len(left.keys) >= t:
            node.keys[i] = max_key(left)
            delete(left, node.keys[i])
        elif len(right.keys) >= t:
            node.keys[i] = min_key(right)
            delete(right, node.keys[i])
        else:
            merge(node, i)           # key đi xuống left.
            delete(left, key)
        return
    if len(node.children[i].keys) == t - 1:
        i = fill(node, i)            # Borrow hoặc merge.
    delete(node.children[i], key)

def fill(parent, i):
    if i > 0 and len(parent.children[i - 1].keys) >= t:
        borrow_from_left(parent, i)
    elif i < len(parent.keys) and len(parent.children[i + 1].keys) >= t:
        borrow_from_right(parent, i)
    elif i < len(parent.keys):
        merge(parent, i)
    else:
        merge(parent, i - 1)
        i -= 1
    return i
```

Trong đó `merge(p, i)` ghép `children[i]`, `keys[i]` và `children[i+1]`. Hàm `borrow_from_right` đưa separator của parent xuống child và đưa key nhỏ nhất của sibling lên thay.

*Các hàm hỗ trợ.* Giả sử leaf có `children` là list rỗng.

```python
def max_key(node):
    while not node.is_leaf:
        node = node.children[-1]
    return node.keys[-1]

def min_key(node):
    while not node.is_leaf:
        node = node.children[0]
    return node.keys[0]

def merge(p, i):
    left, right = p.children[i], p.children.pop(i + 1)
    left.keys += [p.keys.pop(i)] + right.keys   # Separator đi xuống.
    left.children += right.children

def borrow_from_left(p, i):
    child, left = p.children[i], p.children[i - 1]
    child.keys.insert(0, p.keys[i - 1])         # Separator đi xuống.
    p.keys[i - 1] = left.keys.pop()             # Key lớn nhất đi lên.
    if not left.is_leaf:
        child.children.insert(0, left.children.pop())

def borrow_from_right(p, i):
    child, right = p.children[i], p.children[i + 1]
    child.keys.append(p.keys[i])
    p.keys[i] = right.keys.pop(0)
    if not right.is_leaf:
        child.children.append(right.children.pop(0))

def delete_key(tree, key):
    delete(tree.root, key)
    if not tree.root.keys and not tree.root.is_leaf:
        tree.root = tree.root.children[0]       # Height giảm.
```

*Vì sao borrow phải xoay qua parent.* Chuyển thẳng key từ sibling sang child sẽ làm separator ở parent sai. Đưa separator xuống và key của sibling lên giữ đúng thứ tự. Merge tạo node có $(t-1) + 1 + (t-1) = 2t - 1$ key, vừa đúng giới hạn.

=== Ví dụ: borrow

Delete 45. Leaf `45` chỉ có $t - 1 = 1$ key, sibling trái `25` không dư, sibling phải `55|60` còn dư. Hàm `fill` thử bên trái trước, rồi mới đến bên phải.

#pair(
  N("20 | 40 | 50", N("5 | 10"), N("25"), N("45", h: true), N("55 | 60")),
  N("20 | 40 | 55", h: true, N("5 | 10"), N("25"), N("50"), N("60")),
  [50 đi xuống, 55 đi lên, sau đó xóa 45.],
)

=== Ví dụ: merge

Delete 60. Leaf `60` và sibling `50` đều chỉ có 1 key nên merge cùng separator 55.

#pair(
  N("20 | 40 | 55", N("5 | 10"), N("25"), N("50", h: true), N("60", h: true)),
  N("20 | 40", N("5 | 10"), N("25"), N("50 | 55", h: true)),
  [Merge thành 50, 55, 60 rồi xóa 60.],
)

=== Ví dụ: delete key ở internal node

#pair(
  N("20 | 40", h: true, N("5 | 10"), N("25"), N("50 | 55")),
  N("10 | 40", h: true, N("5"), N("25"), N("50 | 55")),
  [Delete 20: predecessor 10 được đưa lên.],
)

Search, insert và delete tốn $O(log_t n)$ lần truy cập node. CPU time là $O(t log_t n)$ nếu dịch array tuyến tính.

= B+ tree

== Khác biệt so với B-tree

- Data chỉ nằm ở leaf. Internal node chỉ giữ *separator key* để định tuyến.
- Leaf liên kết thành linked list, nên range query chỉ cần đi ngang.
- Internal node chứa được nhiều key hơn, nên tree thấp hơn.

Ví dụ trong chương này: leaf và internal node chứa tối đa 3 key. Leaf tối thiểu 2 entry, internal node tối thiểu 1 key. Key *lớn hơn hoặc bằng* separator đi sang phải.

```rust
enum Node<K, V> {
    Internal { keys: Vec<K>, children: Vec<usize> },
    Leaf { entries: Vec<(K, V)>, next: Option<usize> },
}
struct BPlusTree<K, V> {
    arena: Vec<Node<K, V>>,   // Child là index trong arena.
    root: usize,
}
```

*Vì sao database thích B+ tree.* Internal node không chứa value nên fanout lớn hơn, và các level trên thường nằm sẵn trong cache. Mọi search đều đi đến leaf nên latency ổn định. Full scan và `ORDER BY` chỉ cần đi theo chuỗi leaf. Cái giá là separator key bị lưu lặp lại.

*Vì sao dùng arena trong Rust.* Pointer `next` khiến một leaf được tham chiếu từ hai nơi (parent và leaf bên trái), trái với quy tắc một owner. Lưu mọi node trong một `Vec` và tham chiếu bằng index tránh được `Rc` và `RefCell`, đồng thời gần với cách database tham chiếu bằng page ID.

== Search và range query

#flow([range_query(lo, hi)],
  [Đi từ root xuống leaf có thể chứa `lo`, tại mỗi internal node chọn child bằng `upper_bound`.],
  [Duyệt entry trong leaf, bỏ qua key nhỏ hơn `lo`.],
  [Theo pointer `next` sang leaf kế tiếp.],
  [Dừng khi gặp key lớn hơn `hi` hoặc hết leaf.],
)

```python
def find_leaf(node, key):
    while not node.is_leaf:
        node = node.children[upper_bound(node.keys, key)]
    return node

def range_query(root, lo, hi):
    leaf = find_leaf(root, lo)
    while leaf:
        for key, value in leaf.entries:
            if key > hi:
                return
            if key >= lo:
                yield key, value
        leaf = leaf.next
```

#tree(
  N("20 | 40", h: true, N("5 | 10", h: true), N("20 | 30", h: true), N("40 | 50 | 60", h: true)),
  [Range [10, 40] đi xuống leaf đầu rồi đi ngang qua ba leaf.],
)

Point search là trường hợp đặc biệt: gọi `find_leaf` rồi binary search trong leaf. Kể cả khi key xuất hiện ở internal node, search vẫn phải xuống leaf để lấy value.

== Insert

#flow([insert(key, value)],
  [Đi xuống leaf và chèn entry theo thứ tự.],
  [Nếu leaf overflow (4 entry) thì split đôi và *copy* key đầu của nửa phải lên parent.],
  [Nếu internal node overflow (4 key) thì split và *move* key giữa lên parent.],
  [Lặp lại cho đến node không overflow. Nếu root split thì tạo root mới.],
)

```python
def insert(node, key, value):
    if node.is_leaf:
        put_sorted(node.entries, key, value)
        return split_leaf(node) if len(node.entries) > MAX else None
    i = upper_bound(node.keys, key)
    split = insert(node.children[i], key, value)
    if split:
        sep, right = split
        node.keys.insert(i, sep)
        node.children.insert(i + 1, right)
    return split_internal(node) if len(node.keys) > MAX else None

def split_leaf(leaf):
    right = Leaf()
    mid = len(leaf.entries) // 2
    right.entries = leaf.entries[mid:]
    leaf.entries = leaf.entries[:mid]
    right.next, leaf.next = leaf.next, right
    return right.entries[0].key, right    # COPY lên parent.

def split_internal(node):
    right = Internal()
    mid = len(node.keys) // 2
    up = node.keys[mid]
    right.keys = node.keys[mid + 1:]
    right.children = node.children[mid + 1:]
    node.keys = node.keys[:mid]
    node.children = node.children[:mid + 1]
    return up, right                      # MOVE lên parent.
```

Giá trị trả về của `insert` báo cho parent biết child có split hay không. Caller ngoài cùng tạo root mới nếu nhận được kết quả khác `None`.

*Vì sao copy và move khác nhau.* Sau leaf split, entry có key bằng separator nằm ở leaf phải, khớp với quy ước `upper_bound` đưa key bằng separator sang phải. Separator của internal node không mang data, giữ lại bản sao ở dưới sẽ làm số child không còn bằng số key cộng một.

=== Ví dụ: leaf split

#pair(
  N("20 | 40", N("5 | 10"), N("20 | 30"), N("40 | 50 | 60", h: true)),
  N("20 | 40 | 55", h: true, N("5 | 10"), N("20 | 30"), N("40 | 50"), N("55 | 60")),
  [Insert 55: separator 55 được copy lên, vẫn còn trong leaf.],
)

=== Ví dụ: root split

Insert tiếp 70 (vào leaf `55|60`) rồi 80. Leaf split và copy 70 lên. Root có 4 key nên split, key 55 được move lên root mới.

#tree(
  N("55", h: true,
    N("20 | 40", N("5 | 10"), N("20 | 30"), N("40 | 50")),
    N("70", N("55 | 60"), N("70 | 80"))),
  [Height tăng thêm một.],
)

#note("Copy và move")[Leaf split *copy* key lên vì data phải ở lại leaf. Internal split *move* key lên vì nó chỉ dùng để định tuyến.]

== Delete

#flow([delete(key)],
  [Đi xuống leaf và xóa entry.],
  [Nếu leaf còn đủ số entry tối thiểu thì xong.],
  [Nếu underflow và sibling dư: borrow một entry rồi cập nhật separator ở parent.],
  [Nếu sibling không dư: merge hai leaf, nối lại `next`, xóa separator ở parent.],
  [Parent có thể underflow tiếp. Lặp lại lên trên, và hạ root nếu root hết key.],
)

```python
def delete(node, key):
    if node.is_leaf:
        remove_entry(node.entries, key)
        return
    i = upper_bound(node.keys, key)
    delete(node.children[i], key)
    if underflow(node.children[i]):
        rebalance(node, i)

def underflow(node):
    return len(node.entries) < 2 if node.is_leaf else len(node.keys) < 1

def has_spare(node):
    return len(node.entries) > 2 if node.is_leaf else len(node.keys) > 1

def rebalance(p, i):
    if i > 0 and has_spare(p.children[i - 1]):
        borrow_left(p, i)
    elif i < len(p.keys) and has_spare(p.children[i + 1]):
        borrow_right(p, i)
    else:
        merge(p, i - 1 if i > 0 else i)

def borrow_left(p, i):
    child, left = p.children[i], p.children[i - 1]
    if child.is_leaf:
        child.entries.insert(0, left.entries.pop())
        p.keys[i - 1] = child.entries[0].key
    else:
        child.keys.insert(0, p.keys[i - 1])
        p.keys[i - 1] = left.keys.pop()
        child.children.insert(0, left.children.pop())

def borrow_right(p, i):
    child, right = p.children[i], p.children[i + 1]
    if child.is_leaf:
        child.entries.append(right.entries.pop(0))
        p.keys[i] = right.entries[0].key
    else:
        child.keys.append(p.keys[i])
        p.keys[i] = right.keys.pop(0)
        child.children.append(right.children.pop(0))

def merge(p, j):                          # Gộp child j và j + 1.
    left, right = p.children[j], p.children.pop(j + 1)
    sep = p.keys.pop(j)
    if left.is_leaf:
        left.entries += right.entries     # Separator bị bỏ.
        left.next = right.next
    else:
        left.keys += [sep] + right.keys   # Separator đi xuống.
        left.children += right.children
```

*Giải thích flow.* Khác với B-tree ở chương trước, code này đi xuống trước, xóa ở leaf, rồi sửa underflow trên đường quay về. Root được xử lý ở ngoài: nếu root là internal node không còn key thì child duy nhất thành root. Separator có thể vẫn giữ một key đã bị xóa. Điều đó hợp lệ vì nó chỉ cần chia đúng hai phía.

#pair(
  N("20 | 40", N("5 | 10"), N("20 | 30", h: true), N("40 | 50 | 60")),
  N("20 | 50", h: true, N("5 | 10"), N("20 | 40"), N("50 | 60")),
  [Delete 30: borrow 40 và đổi separator thành 50.],
)

#pair(
  N("20 | 50", N("5 | 10", h: true), N("20 | 40"), N("50 | 60")),
  N("50", h: true, N("5 | 20 | 40"), N("50 | 60")),
  [Delete 10: merge hai leaf và bỏ separator 20.],
)

Search, insert và delete tốn $O(log n)$. Range query trả về $k$ entry tốn $O(log n + k)$.

= LSM tree

== Kiến trúc

Log-Structured Merge tree optimize cho write. Data được ghi sequential, không sửa tại chỗ. LSM là một *storage architecture* nhiều level hơn là một tree đơn lẻ.

#table(columns: (auto, auto, 1fr), align: (left, center, left),
  [Component], [Vị trí], [Vai trò],
  [WAL], [Disk], [Append-only log dùng để recovery.],
  [MemTable], [RAM], [Sorted structure nhận mọi write.],
  [Immutable MemTable], [RAM], [MemTable đã đầy, đang chờ flush.],
  [SSTable L0], [Disk], [File immutable, sorted. Key range có thể overlap.],
  [SSTable L1+], [Disk], [Với leveled compaction, các file cùng level không overlap.],
)

Một SSTable thường gồm các *data block*, một *sparse index* (key đầu của mỗi block) và một *Bloom filter*.

*Vì sao ghi sequential.* B+ tree sửa page tại chỗ: đổi vài byte vẫn phải ghi lại cả page ở một vị trí random. LSM gom nhiều thay đổi trong RAM rồi ghi ra một lần thành file lớn liên tục. Đổi lại, một key có thể có nhiều version ở nhiều file, nên read phải tìm nhiều nơi và cần compaction dọn dẹp.

== Write path

#flow([put(key, value)],
  [Append record vào WAL và `fsync` theo durability policy.],
  [Insert vào MemTable. Đến đây write được coi là xong.],
  [Nếu MemTable đạt limit: đổi nó thành immutable, tạo MemTable và WAL mới.],
  [Background thread flush bản immutable thành SSTable L0.],
  [Sau khi SSTable nằm an toàn trên disk, xóa WAL cũ.],
)

```python
def put(key, value):
    wal.append(key, value)          # Ghi log trước.
    memtable.insert(key, value)
    if memtable.size >= LIMIT:
        frozen, memtable = memtable, MemTable()
        old_wal, wal = wal, Wal.new()
        schedule(flush, frozen, old_wal)

def flush(frozen, old_wal):
    table = SSTable.write(frozen.iter_sorted())
    levels[0].prepend(table)        # File mới nhất đứng đầu.
    old_wal.remove()

def delete(key):
    put(key, TOMBSTONE)

def recover():
    for wal_file in wal_files_oldest_first():
        for key, value in wal_file.replay():
            memtable.insert(key, value)
```

`delete` không xóa data cũ mà ghi một *tombstone*. Tombstone che các version cũ nằm ở level dưới.

*Giải thích các điểm quan trọng.* WAL phải được ghi trước MemTable: nếu process crash sau khi báo thành công, record vẫn còn trên disk để `recover` replay theo thứ tự cũ đến mới. `fsync` mỗi write thì bền nhất nhưng chậm. Group commit gom nhiều write vào một `fsync`. Đổi MemTable thành immutable giúp write tiếp tục trong lúc flush. Nếu flush không kịp, database phải giảm tốc write (*write stall*).

== Read path

#flow([get(key)],
  [Tìm trong MemTable, rồi các immutable MemTable.],
  [Tìm trong L0 từ file mới đến cũ.],
  [Từ L1 trở đi, mỗi level chỉ cần kiểm tra một file có key range chứa key.],
  [Với mỗi file: hỏi Bloom filter, tra sparse index, đọc một data block.],
  [Dừng ở version đầu tiên tìm được. Nếu đó là tombstone thì trả về không tồn tại.],
)

```python
def get(key):
    for source in [memtable, *immutables, *sstables_newest_first()]:
        if source.may_contain(key):
            found = source.lookup(key)
            if found is not None:
                return None if found == TOMBSTONE else found
    return None
```

*Vì sao dừng ở version đầu tiên.* Source được duyệt từ mới đến cũ, nên lần gặp đầu tiên là giá trị hiện tại. Phải kiểm tra `is not None` rồi mới kiểm tra tombstone: "không có trong file này" nghĩa là tìm tiếp, còn tombstone nghĩa là đã bị xóa và phải dừng.

*Tra trong một SSTable.* Sparse index chỉ giữ key đầu của mỗi block, đủ nhỏ để nằm trong RAM. Binary search trên đó cho đúng một block cần đọc. Đọc key không tồn tại là trường hợp đắt nhất vì không dừng sớm được, và Bloom filter giải quyết đúng trường hợp này.

== Ví dụ từng bước

#table(columns: (auto, auto, auto), align: left,
  [Operation], [MemTable], [SSTable (mới → cũ)],
  [`put(a, 1)`], [a=1], [rỗng],
  [`put(b, 2)`], [a=1, b=2], [rỗng],
  [`flush`], [rỗng], [S1 {a=1, b=2}],
  [`put(a, 3)`], [a=3], [S1],
  [`delete(b)`], [a=3, b=TOMB], [S1],
  [`flush`], [rỗng], [S2 {a=3, b=TOMB}, S1],
  [`compact`], [rỗng], [S3 {a=3}],
)

Trước khi compact, `get(b)` gặp tombstone trong S2 nên dừng và không đọc S1. Ở bước compact cuối không còn data cũ hơn, vì vậy tombstone được bỏ.

== Compaction

#flow([compaction],
  [Chọn các SSTable đầu vào theo policy.],
  [Mở iterator sorted trên từng file và dùng min-heap để k-way merge.],
  [Với cùng một key, chỉ giữ version mới nhất.],
  [Bỏ tombstone nếu chắc chắn không còn version cũ ở level dưới.],
  [Ghi file mới, cập nhật manifest atomically, rồi xóa file cũ.],
)

```python
def compact(inputs, is_bottom):         # inputs: mới → cũ.
    last_key = None
    for key, age, value in kway_merge(inputs):   # Sort theo (key, age).
        if key == last_key:
            continue                    # Version cũ hơn.
        last_key = key
        if value == TOMBSTONE and is_bottom:
            continue
        output.write(key, value)
```

*Giải thích k-way merge.* Mỗi file đã sorted, nên heap chỉ cần giữ phần tử đầu của $k$ file. Tổng cộng $N$ record tốn $O(N log k)$ và không cần nạp cả file vào RAM.

```python
def kway_merge(inputs):                 # age 0 là file mới nhất.
    iters = [iter(f) for f in inputs]
    heap = []
    def pull(age):
        item = next(iters[age], None)
        if item:
            key, value = item
            heappush(heap, (key, age, value))
    for age in range(len(iters)):
        pull(age)
    while heap:
        key, age, value = heappop(heap)
        yield key, age, value
        pull(age)
```

*Vì sao tombstone chỉ bỏ được ở đáy.* Nếu bỏ tombstone khi level dưới còn version cũ, lần read sau sẽ tìm thấy version đó và key đã xóa "sống lại".

- *Size-tiered:* gộp các file cùng cỡ. Write rẻ hơn nhưng tốn space và read chậm hơn.
- *Leveled:* mỗi level lớn gấp khoảng 10 lần level trên. Read tốt hơn nhưng rewrite nhiều hơn.

== Bloom filter

Bloom filter gồm $m$ bit và $k$ hash function. *Add* bật $k$ bit của key. *Query* kiểm tra $k$ bit đó: chỉ cần một bit bằng 0 thì key chắc chắn không tồn tại. Cả $k$ bit bằng 1 thì key *có thể* tồn tại.

Ví dụ giả định $m = 8$, $k = 2$: `a` bật bit 1 và 4, `b` bật bit 4 và 6. Query `c` rơi vào bit 2 và 4, bit 2 bằng 0 nên trả lời không. Query `d` rơi vào bit 1 và 6 đều bằng 1 dù `d` chưa được add. Đó là false positive.

$ p approx (1 - e^(-k n \/ m))^k, quad k_"opt" = m / n ln 2 $

```python
class Bloom:
    def __init__(self, m, k):
        self.bits, self.k = [False] * m, k

    def positions(self, key):
        return (hash_i(key, i) % len(self.bits) for i in range(self.k))

    def add(self, key):
        for p in self.positions(key):
            self.bits[p] = True

    def may_contain(self, key):
        return all(self.bits[p] for p in self.positions(key))
```

*Vì sao không có false negative.* Bit chỉ được bật, không bao giờ tắt, nên mọi bit của key đã add vẫn bằng 1. Cũng vì vậy bản cơ bản không hỗ trợ delete. SSTable là immutable nên hạn chế này không thành vấn đề.

*Chọn kích thước.* Với $m slash n = 10$ bit mỗi key và $k = 7$, $p approx 0.82%$. Nghĩa là tốn khoảng 1.25 byte mỗi key để tránh được hơn 99% lần đọc disk vô ích.

#note("Ba loại amplification")[*Write amplification* là số byte ghi xuống disk trên mỗi byte data. *Read amplification* là số lần đọc cho một query. *Space amplification* là dung lượng chiếm trên dung lượng thật. Compaction policy là trade-off giữa ba đại lượng này.]

= Segment tree

== Cấu trúc

Mỗi node lưu kết quả gộp của một segment. Phép gộp phải có tính *associative* và có identity (monoid): sum, min, max, gcd. Root quản lý $[0, n-1]$, mỗi node chia đôi segment của nó. Node $v$ có child $2v$ và $2v + 1$.

#tree(
  N("24", N("14", N("7", N("5"), N("2")), N("7")),
          N("10", N("4", N("1"), N("3")), N("6"))),
  [Sum segment tree của array [5, 2, 7, 1, 3, 6].],
)

*Vì sao cần cấu trúc này.* Với array thường, update tốn $O(1)$ nhưng tính sum một đoạn tốn $O(n)$. Với prefix sum, query tốn $O(1)$ nhưng update tốn $O(n)$. Segment tree balance được hai phía: cả hai đều $O(log n)$.

*Monoid.* Associative cho phép gộp theo nhóm bất kỳ: $(a plus.o b) plus.o c = a plus.o (b plus.o c)$. Identity là giá trị không làm đổi kết quả: 0 cho sum và gcd, $+infinity$ cho min, $-infinity$ cho max. Phép gộp không cần giao hoán, miễn là luôn gộp trái trước phải sau.

== Build

#flow([build(v, l, r)],
  [Nếu `l == r`: node là leaf, lưu `a[l]`.],
  [Ngược lại build left trên $[l, m]$ và right trên $[m+1, r]$.],
  [Gộp kết quả hai child vào node $v$ (postorder).],
)

```python
def build(v, l, r):
    if l == r:
        tree[v] = a[l]
        return
    m = (l + r) // 2
    build(2*v, l, m)
    build(2*v+1, m+1, r)
    tree[v] = combine(tree[2*v], tree[2*v+1])
```

*Giải thích complexity.* Build thăm mỗi node một lần. Tree có $n$ leaf và $n - 1$ internal node nên tốn $O(n)$. Cần $4n$ ô vì cách đánh số $2v$, $2v+1$ để lại khoảng trống khi $n$ không phải lũy thừa của 2.

== Range query

Mỗi node rơi vào một trong ba trường hợp so với query $[q_l, q_r]$: nằm ngoài (trả identity), nằm trọn bên trong (trả `tree[v]`), hoặc giao một phần (đi xuống cả hai child).

```python
def query(v, l, r, ql, qr):
    if qr < l or r < ql:
        return IDENTITY
    if ql <= l and r <= qr:
        return tree[v]
    m = (l + r) // 2
    return combine(query(2*v, l, m, ql, qr),
                   query(2*v+1, m+1, r, ql, qr))
```

*Vì sao query là $O(log n)$.* Ở mỗi level, chỉ node chứa biên trái và node chứa biên phải mới có thể giao một phần. Mỗi node như vậy mở hai child, nên mỗi level thăm nhiều nhất 4 node.

=== Trace query(1, 4)

#table(columns: (auto, auto, auto, auto), align: left,
  [Node], [Segment], [Trường hợp], [Trả về],
  [1], [[0, 5]], [Giao một phần], [9 + 4 = 13],
  [2], [[0, 2]], [Giao một phần], [2 + 7 = 9],
  [4], [[0, 1]], [Giao một phần], [0 + 2 = 2],
  [8], [[0, 0]], [Ngoài], [0],
  [9], [[1, 1]], [Trong], [2],
  [5], [[2, 2]], [Trong], [7],
  [3], [[3, 5]], [Giao một phần], [4 + 0 = 4],
  [6], [[3, 4]], [Trong], [4],
  [7], [[5, 5]], [Ngoài], [0],
)

== Point update

#flow([update(pos, value)],
  [Đi từ root xuống leaf chứa `pos`.],
  [Gán value mới tại leaf.],
  [Khi recursion quay về, tính lại mọi ancestor.],
)

```python
def update(v, l, r, pos, value):
    if l == r:
        tree[v] = value
        return
    m = (l + r) // 2
    if pos <= m:
        update(2*v, l, m, pos, value)
    else:
        update(2*v+1, m+1, r, pos, value)
    tree[v] = combine(tree[2*v], tree[2*v+1])
```

#tree(
  N("28", h: true, N("14", N("7", N("5"), N("2")), N("7")),
          N("14", h: true, N("8", h: true, N("5", h: true), N("3")), N("6"))),
  [Sau update(3, 5): chỉ các node trên một path thay đổi.],
)

*Giải thích.* Chỉ các segment chứa `pos` bị ảnh hưởng, và chúng tạo thành đúng một path từ root đến leaf. Mọi node khác giữ nguyên, đó là lý do update tốn $O(log n)$.

== Lazy propagation

Range update trực tiếp từng leaf tốn $O(n)$. Lazy propagation dừng ở node nằm trọn trong range, cập nhật giá trị của node và *ghi nợ* phần update cho child. Khoản nợ chỉ được đẩy xuống khi cần đi qua node đó.

#flow([range_add(ql, qr, d)],
  [Nằm ngoài: không làm gì.],
  [Nằm trọn: gọi `apply` để tăng sum thêm $d times$ length và cộng $d$ vào `lazy`.],
  [Giao một phần: `push` lazy xuống child, gọi recursive, rồi tính lại sum.],
)

```python
def apply(v, length, d):
    tree[v] += d * length
    lazy[v] += d

def push(v, l, r):
    if lazy[v] != 0:
        m = (l + r) // 2
        apply(2*v, m - l + 1, lazy[v])
        apply(2*v+1, r - m, lazy[v])
        lazy[v] = 0

def range_add(v, l, r, ql, qr, d):
    if qr < l or r < ql:
        return
    if ql <= l and r <= qr:
        apply(v, r - l + 1, d)
        return
    push(v, l, r)
    m = (l + r) // 2
    range_add(2*v, l, m, ql, qr, d)
    range_add(2*v+1, m+1, r, ql, qr, d)
    tree[v] = tree[2*v] + tree[2*v+1]

def query_lazy(v, l, r, ql, qr):
    if qr < l or r < ql:
        return 0
    if ql <= l and r <= qr:
        return tree[v]
    push(v, l, r)
    m = (l + r) // 2
    return (query_lazy(2*v, l, m, ql, qr)
            + query_lazy(2*v+1, m+1, r, ql, qr))
```

Ví dụ `range_add(0, 4, 2)` trên array gốc: node 2 (segment [0, 2]) nhận sum 20 và lazy 2. Node 6 (segment [3, 4]) nhận sum 8 và lazy 2. Node 3 thành 14, root thành 34. Các node bên dưới node 2 và node 6 chưa đổi.

Sau đó `query_lazy(1, 1)` đi qua node 2 nên push xuống: node 4 thành 11, node 5 thành 9. Qua node 4 lại push: leaf [1, 1] thành 4, đúng bằng $2 + 2$.

*Invariant của lazy.* `tree[v]` luôn đúng với mọi update đã áp vào segment của $v$ hoặc bên trong nó. `lazy[v]` là phần $v$ đã nhận nhưng child chưa nhận. Vì vậy phải `push` trước khi đi xuống child. Khi dùng lazy, point update cũng phải `push` trên path đi.

*Đổi phép toán.* Với range add kết hợp min hoặc max, `apply` cộng $d$ vào node mà không nhân length. Với range assign, lazy mới *ghi đè* lazy cũ, và cần một giá trị riêng để biểu diễn "không có lazy".

#table(columns: (1fr, 1fr), align: center,
  [Operation], [Complexity],
  [Build], [$O(n)$],
  [Query, point update, range update], [$O(log n)$],
  [Memory], [$4n$ phần tử là đủ],
)

= Trie và radix tree

== Trie

Trie lưu string theo từng ký tự. Path từ root đến node biểu diễn một prefix. Flag `is_word` đánh dấu node kết thúc một từ.

#tree(
  N("·", N("i", N("n", h: true, N("n", h: true))),
    N("t", N("e", N("a", h: true), N("n", h: true)), N("o", h: true))),
  [Trie chứa in, inn, tea, ten, to. Node có is_word được highlight.],
)

*Ý tưởng.* Các từ chung prefix dùng chung path, nên câu hỏi "có từ nào bắt đầu bằng `te`" chỉ tốn 2 bước, không phụ thuộc số từ. Hash table trả lời tìm đúng từ rất nhanh nhưng không trả lời được câu hỏi theo prefix.

*Chọn kiểu lưu child.* Array cố định (26 ô cho chữ thường) truy cập $O(1)$ nhưng tốn memory. Hash map tiết kiệm hơn khi node thưa. Sorted map cho phép liệt kê theo thứ tự từ điển.

=== Insert và search

#flow([insert(word) và search(word)],
  [Bắt đầu tại root, đọc từng ký tự.],
  [Đi theo child tương ứng. Insert tạo child nếu thiếu, còn search dừng và trả về false.],
  [Hết string: insert bật `is_word`, search trả về giá trị của `is_word`.],
)

```python
def insert(root, word):
    node = root
    for ch in word:
        node = node.children.setdefault(ch, TrieNode())
    node.is_word = True

def walk(root, s):
    node = root
    for ch in s:
        if ch not in node.children:
            return None
        node = node.children[ch]
    return node

def search(root, word):
    node = walk(root, word)
    return node is not None and node.is_word

def starts_with(root, prefix):
    return walk(root, prefix) is not None
```

`search("te")` trả về false vì node `e` không có `is_word`, còn `starts_with("te")` trả về true.

*Autocomplete* là `walk` đến node của prefix rồi DFS subtree đó:

```python
def words_with(root, prefix):
    node = walk(root, prefix)
    def dfs(n, path):
        if n.is_word:
            yield path
        for ch in sorted(n.children):
            yield from dfs(n.children[ch], path + ch)
    if node:
        yield from dfs(node, prefix)
```

=== Delete

#flow([delete(word)],
  [Đi recursive xuống node cuối của word và tắt `is_word`.],
  [Trên đường quay về, xóa node không còn child và không kết thúc từ nào.],
)

```python
def delete(node, word, i=0):        # True nghĩa là node nên bị xóa.
    if i == len(word):
        node.is_word = False
    else:
        child = node.children.get(word[i])
        if child is None:
            return False
        if delete(child, word, i + 1):
            del node.children[word[i]]
    return not node.is_word and not node.children
```

Caller không bao giờ xóa root. Ví dụ delete `inn` chỉ xóa node `n` cuối. Delete `in` khi còn `inn` chỉ tắt flag.

== Radix tree

Radix tree nén chuỗi node một child thành một edge mang nhãn là string. Trong hình, nhãn của edge được viết trong child.

#tree(
  N("·", N("in", h: true, N("n", h: true)),
    N("t", N("e", N("a", h: true), N("n", h: true)), N("o", h: true))),
  [Radix tree của cùng tập từ.],
)

#flow([insert(word)],
  [Tìm child có nhãn bắt đầu bằng ký tự đầu của word.],
  [Không có child: tạo leaf mang toàn bộ phần còn lại.],
  [Có child: tính *longest common prefix* giữa word và nhãn.],
  [Nếu prefix ngắn hơn nhãn: *split edge* bằng một node trung gian.],
  [Gọi recursive với phần còn lại của word. Phần còn lại rỗng thì bật `is_word`.],
)

```python
def insert(node, word):
    if word == "":
        node.is_word = True
        return
    child = node.children.get(word[0])
    if child is None:
        node.children[word[0]] = Node(label=word, is_word=True)
        return
    p = common_prefix_len(child.label, word)
    if p < len(child.label):                 # Split edge.
        mid = Node(label=child.label[:p])
        child.label = child.label[p:]
        mid.children[child.label[0]] = child
        node.children[word[0]] = mid
        child = mid
    insert(child, word[p:])

def search(node, word):
    while word:
        child = node.children.get(word[0])
        if child is None or not word.startswith(child.label):
            return False
        word = word[len(child.label):]
        node = child
    return node.is_word
```

*Vì sao radix tree tiết kiệm.* Sau khi nén, mọi node không phải root và không kết thúc từ đều có ít nhất 2 child. Với $N$ từ, số node chỉ là $O(N)$, không còn phụ thuộc tổng số ký tự.

=== Ví dụ split edge

#pair(
  N("·", N("tea", h: true)),
  N("·", N("te", h: true, N("a"), N("n"))),
  [Insert ten: common prefix là te. Node bị split được highlight.],
)

#pair(
  N("·", N("te", h: true, N("a"), N("n"))),
  N("·", N("t", h: true, N("e", N("a"), N("n")), N("o"))),
  [Insert to: common prefix là t. Node bị split được highlight.],
)

Khi delete, nếu một node không kết thúc từ và chỉ còn một child thì merge nó với child bằng cách nối hai nhãn. Root không bị merge.

```python
def delete(node, word):              # True nếu word có trong tree.
    if word == "":
        found = node.is_word
        node.is_word = False
        return found
    child = node.children.get(word[0])
    if child is None or not word.startswith(child.label):
        return False
    if not delete(child, word[len(child.label):]):
        return False
    if not child.is_word:
        if not child.children:
            del node.children[word[0]]
        elif len(child.children) == 1:          # Merge edge.
            only = next(iter(child.children.values()))
            only.label = child.label + only.label
            node.children[word[0]] = only
    return True
```

Với string dài $L$, search và insert tốn $O(L)$, không phụ thuộc số từ (giả sử chọn child trong $O(1)$). Trong Rust cần phân biệt `u8` và `char` khi xử lý Unicode, vì không được cắt string giữa một UTF-8 code point.

= Merkle tree

== Cấu trúc

Leaf lưu hash của data. Internal node lưu hash của hai child hash ghép lại. Thay đổi một byte data làm đổi mọi hash trên path lên root, nên chỉ cần so sánh *root hash* là biết hai tập data có giống nhau.

#tree(
  N("root", N("h01", N("h0"), N("h1")), N("h23", N("h2"), N("h3"))),
  [Merkle tree của bốn block d0 đến d3.],
)

*Cryptographic hash.* Cấu trúc này dựa trên *collision resistance* của hash function: gần như không thể tìm hai input khác nhau cho cùng output. Nhờ đó một root hash ngắn (32 byte với SHA-256) đại diện cho toàn bộ data. Root phải đến từ nguồn tin cậy, nếu không kẻ tấn công thay cả data lẫn root.

== Build

#flow([build(blocks)],
  [Hash từng block thành level đáy.],
  [Ghép từng cặp kề nhau thành level trên.],
  [Node lẻ cuối level được đưa thẳng lên, không nhân đôi.],
  [Lặp đến khi còn một hash, đó là root.],
)

```python
def leaf_hash(data):
    return sha256(b"\x00" + data)

def node_hash(left, right):
    return sha256(b"\x01" + left + right)

def build(blocks):                      # Giả sử blocks khác rỗng.
    levels = [[leaf_hash(b) for b in blocks]]
    while len(levels[-1]) > 1:
        cur, nxt = levels[-1], []
        for i in range(0, len(cur) - 1, 2):
            nxt.append(node_hash(cur[i], cur[i + 1]))
        if len(cur) % 2 == 1:
            nxt.append(cur[-1])
        levels.append(nxt)
    return levels
```

*Trường hợp số block lẻ.* Với 5 block, level đáy là `h0..h4`. Level trên là `h01`, `h23`, `h4` (đưa thẳng lên), tiếp theo là `h0123`, `h4`, cuối cùng root là hash của `h0123` và `h4`. Proof của `d4` chỉ gồm một hash là `h0123`, vì hai level đầu nó không có sibling.

== Inclusion proof

Proof chứng minh một block thuộc tập data mà không cần gửi toàn bộ tập. Nó gồm hash của sibling ở mỗi level, kèm vị trí trái hoặc phải.

#flow([prove(index) và verify(data, proof, root)],
  [Prover bắt đầu ở leaf `index`, lấy sibling `index ^ 1` nếu tồn tại.],
  [Chia `index` cho 2 để lên level trên, lặp đến root.],
  [Verifier hash data, rồi ghép lần lượt với từng sibling theo đúng phía.],
  [So sánh kết quả với root tin cậy.],
)

```python
def prove(levels, index):
    proof = []
    for level in levels[:-1]:
        s = index ^ 1
        if s < len(level):
            proof.append((level[s], s < index))   # (hash, is_left)
        index //= 2
    return proof

def verify(data, proof, root):
    h = leaf_hash(data)
    for sibling, is_left in proof:
        h = node_hash(sibling, h) if is_left else node_hash(h, sibling)
    return h == root
```

#tree(
  N("root", N("h01", h: true, N("h0"), N("h1")), N("h23", N("h2"), N("h3", h: true))),
  [Proof cho d2 gồm h3 và h01.],
)

Verifier tính `h2 = leaf_hash(d2)`, rồi `h23 = node_hash(h2, h3)`, rồi `root = node_hash(h01, h23)`. Proof dài $O(log n)$.

*Vì sao proof đủ tin cậy.* Muốn chứng minh một block giả mà vẫn ra đúng root, kẻ tấn công phải tạo được collision ở ít nhất một level. Với 1 triệu block, proof chỉ có 20 hash, tức 640 byte. Git, BitTorrent, blockchain và Certificate Transparency dùng ý tưởng này.

== Update và so sánh

Update một block chỉ cần hash lại leaf và các ancestor, tốn $O(log n)$ lần hash. Để tìm block khác nhau giữa hai replica cùng cấu trúc, ta đi từ root: subtree có hash giống nhau thì bỏ qua, khác nhau thì đi xuống. Cách này được gọi là *anti-entropy*.

```python
def diff(a, b):                  # Hai tree cùng shape.
    if a.hash == b.hash:
        return []
    if a.is_leaf:
        return [a.index]
    out = diff(a.left, b.left)
    if a.right:
        out += diff(a.right, b.right)
    return out
```

*Giải thích `diff`.* Hai hash bằng nhau thì cả subtree coi như giống nhau và không cần gửi gì thêm. Nếu có $k$ block khác nhau, số node phải so sánh là $O(k log n)$ thay vì $O(n)$. Hàm trên yêu cầu hai tree cùng shape, nên replica thường chia data theo key range cố định.

#note("Hai lỗi bảo mật thường gặp")[Thứ nhất, không phân biệt leaf hash và node hash cho phép giả internal node thành leaf. Prefix `0x00` và `0x01` (theo RFC 6962) ngăn điều này. Thứ hai, nhân đôi node lẻ có thể khiến hai dãy data khác nhau có cùng root (CVE-2012-2459 của Bitcoin).]

= So sánh và lựa chọn

#table(columns: (auto, auto, auto, 1fr), align: (left, center, center, left),
  [Structure], [Search], [Update], [Dùng khi],
  [BST], [$O(h)$], [$O(h)$], [Học nền tảng, data nhỏ.],
  [Red-Black], [$O(log n)$], [$O(log n)$], [Ordered map trong RAM.],
  [B-tree], [$O(log n)$], [$O(log n)$], [Disk index, in-memory map.],
  [B+ tree], [$O(log n)$], [$O(log n)$], [Database cần range query.],
  [LSM tree], [Nhiều level], [Rẻ (amortized)], [Write-heavy workload.],
  [Segment tree], [$O(log n)$], [$O(log n)$], [Range query trên array.],
  [Trie, radix], [$O(L)$], [$O(L)$], [Prefix search, autocomplete, routing.],
  [Merkle tree], [Proof $O(log n)$], [$O(log n)$], [Kiểm tra data integrity.],
)

#note("Mở rộng sau này")[AVL, Treap, Fenwick tree, DSU, LCA bằng binary lifting và Heavy-Light Decomposition là các chủ đề tiếp theo phù hợp.]

== Câu hỏi để chọn cấu trúc

- Data nằm trên disk và cần cả point lookup lẫn range: B+ tree.
- Write nhiều hơn read rất nhiều: LSM tree.
- Array cố định kích thước, vừa update vừa query đoạn: segment tree.
- Key là string và truy vấn theo prefix: trie hoặc radix tree.
- Cần chứng minh hoặc đối chiếu data giữa các bên: Merkle tree.

Trong thực tế các cấu trúc thường đi cùng nhau. Ví dụ một LSM database dùng sorted structure làm MemTable, Bloom filter cho từng SSTable, và có thể dùng Merkle tree để đồng bộ replica.
