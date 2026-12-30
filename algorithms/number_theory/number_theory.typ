#set document(title: "Number Theory")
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
  #text(size: 30pt, weight: "bold")[Number Theory]
  #v(0.4cm)
  #text(size: 13pt)[Lý thuyết, divisibility, primes, modular arithmetic, combinatorics và Python-like pseudocode.]
  #v(1.2cm)
]
#outline(title: [Mục lục], depth: 2, indent: auto)

= Foundations

== Integer Arithmetic

*Number Theory* trong thuật toán nghiên cứu tính chất của integer và các phép toán trên integer. Những chủ đề xuất hiện thường xuyên gồm divisibility, prime, factorization, gcd, modular arithmetic, congruence và combinatorics.

#table(
  columns: (auto, 1fr),
  [Term], [Ý nghĩa],
  [Divisor], [`d` là divisor của `n` nếu `n mod d = 0`],
  [Prime], [Integer lớn hơn 1 chỉ có hai positive divisors là 1 và chính nó],
  [Composite], [Integer lớn hơn 1 không phải prime],
  [Coprime], [Hai integer có gcd bằng 1],
  [Congruence], [`a ≡ b (mod m)` nếu `m` chia hết `a-b`],
  [Residue], [Lớp dư modulo `m`],
  [Prime factorization], [Biểu diễn integer thành tích các prime powers],
)

== Divisibility

Nếu `d` chia hết `a` và `b`, thì `d` chia hết mọi linear combination `xa + yb` với `x,y` là integer.

Tính chất này là nền tảng của Euclidean Algorithm. Khi thay `a` bằng `a-qb`, tập common divisor không đổi. Vì vậy gcd có thể được giữ nguyên trong khi số nhỏ dần.

== Fundamental Theorem of Arithmetic

Mọi integer `n > 1` có thể được biểu diễn thành tích các prime. Biểu diễn này là duy nhất nếu không xét thứ tự:

$ n = p_1^(e_1) p_2^(e_2) ... p_k^(e_k) $

Ví dụ:

$ 360 = 2^3 times 3^2 times 5 $

#tree(
  N("360", N("2³"), N("3²"), N("5")),
  [Prime factorization của 360. Mỗi prime được gắn với exponent của nó.],
)

Prime factorization cho phép suy ra nhanh số divisor, tổng divisor, gcd, lcm và nhiều arithmetic function.

= GCD và Euclidean Algorithm

== Greatest Common Divisor

`gcd(a,b)` là positive integer lớn nhất chia hết cả `a` và `b`. Nếu một trong hai số bằng 0, theo convention thông dụng:

- `gcd(a,0) = |a|`.
- `gcd(0,b) = |b|`.
- `gcd(0,0)` thường được định nghĩa là 0 trong thư viện số học.

GCD có thể tính bằng prime factorization, nhưng factorization thường đắt hơn cần thiết.

== Euclidean Algorithm

Identity quan trọng:

$ gcd(a,b) = gcd(b, a mod b) $

Viết `a = qb + r`. Một số chia hết cả `a` và `b` khi và chỉ khi chia hết `b` và `r`. Do đó hai cặp có cùng common divisors.

$ gcd(252, 105) = gcd(105, 42) = gcd(42, 21) = gcd(21, 0) = 21 $

Trace:

#table(
  columns: (auto, auto, auto, auto),
  [a], [b], [a \/\/ b], [a mod b],
  [252], [105], [2], [42],
  [105], [42], [2], [21],
  [42], [21], [2], [0],
)

Khi remainder bằng 0, divisor hiện tại là gcd.

```python
def gcd(a, b):
    while b != 0:
        a, b = b, a % b
    return abs(a)
```

Complexity $O(log min(a,b))$ phép chia theo mô hình arithmetic unit-cost. Với integer rất lớn, chi phí thực tế còn phụ thuộc số bit của operand.

== Least Common Multiple

Với positive integer:

$ lcm(a,b) = |a times b| / gcd(a,b) $

Nên chia trước rồi mới nhân để giảm intermediate value:

```python
def lcm(a, b):
    if a == 0 or b == 0:
        return 0
    return abs(a // gcd(a, b) * b)
```

Trong fixed-width integer, phép nhân vẫn có thể overflow nếu kết quả vượt kiểu dữ liệu.

= Extended Euclidean Algorithm

== Bézout Identity

Extended Euclidean Algorithm tìm `g,x,y` sao cho:

$ a x + b y = g = gcd(a,b) $

Hai hệ số `x` và `y` gọi là Bézout coefficients.

Nếu `a` và `b` coprime, ta có:

$ a x + b y = 1 $

Lấy modulo `b`, ta được `a x ≡ 1 (mod b)`. Vì vậy `x` là modular inverse của `a` modulo `b`.

== Back-substitution

Euclidean Algorithm tạo chuỗi phương trình có remainder. Extended Euclid thay remainder bằng linear combination để biểu diễn gcd.

Ví dụ:

- `252 = 2 × 105 + 42`
- `105 = 2 × 42 + 21`
- `42 = 2 × 21 + 0`

Bắt đầu từ dòng cuối khác 0:

$ 21 = 105 - 2 times 42 $

Thay `42 = 252 - 2 × 105`:

$ 21 = 5 times 105 - 2 times 252 $

Vậy một cặp hệ số là `x = -2`, `y = 5`.

#table(columns: (auto, auto, auto, auto), align: center,
  [$r$], [$q$], [$x$], [$y$],
  [252], [], [1], [0],
  [105], [], [0], [1],
  [42], [2], [1], [−2],
  [21], [2], [−2], [5],
  [0], [2], [5], [−12],
)

Mỗi dòng thỏa $r = 252 x + 105 y$. Dòng mới bằng dòng trước đó hai bước trừ $q$ lần dòng ngay trên.

```python
def extended_gcd(a, b):
    if b == 0:
        return a, 1, 0

    g, x1, y1 = extended_gcd(b, a % b)
    x = y1
    y = x1 - (a // b) * y1
    return g, x, y
```

== Linear Diophantine Equation

Xét phương trình:

$ a x + b y = c $

Phương trình có nghiệm integer khi và chỉ khi `gcd(a,b)` chia hết `c`.

Nếu `g = gcd(a,b)` và `(x0,y0)` là một nghiệm, toàn bộ nghiệm có dạng:

- `x = x0 + k × (b/g)`
- `y = y0 - k × (a/g)`

với `k` là integer.

Ứng dụng:

- Tìm số lần dùng hai loại vật liệu để đạt tổng.
- Tìm nghiệm nguyên của phương trình tuyến tính.
- Kiểm tra điều kiện reachability trong bài toán jug.
- Giải một số dạng congruence.

```python
def solve_diophantine(a, b, c):        # a, b >= 0, không đồng thời bằng 0.
    g, x, y = extended_gcd(a, b)
    if c % g != 0:
        return None
    k = c // g
    return x * k, y * k, b // g, -(a // g)   # x0, y0, bước x, bước y
```

*Ví dụ.* $252 x + 105 y = 63$: vì $63 = 3 dot 21$ nên $(x_0, y_0) = (-6, 15)$.

= Modular Arithmetic

== Residue Classes

Modulo `m` chia integer thành `m` residue classes:

`0, 1, ..., m-1`.

Hai số cùng residue modulo `m` nếu hiệu của chúng chia hết cho `m`.

#table(columns: (auto, auto, auto, auto, auto, auto), align: center,
  [Residue], [0], [1], [2], [3], [4],
  [Số âm cùng lớp], [−5], [−4], [−3], [−2], [−1],
  [Số dương cùng lớp], [5], [6], [7], [8], [9],
)

== Arithmetic Rules

Với modulus `m`:

- Addition: `(a+b) mod m`.
- Subtraction: `(a-b) mod m`.
- Multiplication: `(a×b) mod m`.
- Exponentiation: `a^e mod m`.

Có thể reduce operand sau mỗi phép toán vì kết quả modulo không đổi.

Phép chia khác với ba phép toán trên. Không thể tự động chia hai residue. Cần modular inverse của divisor.

== Negative residues

Trong toán học, residue chuẩn thường thuộc `[0,m-1]`. Trong một số ngôn ngữ, toán tử remainder với số âm có thể trả kết quả âm.

Để chuẩn hóa:

`((x % m) + m) % m`

Giả sử `m > 0`.

== Binary Exponentiation

Tính `a^e` trực tiếp cần `e-1` phép nhân. Binary Exponentiation dùng biểu diễn nhị phân của exponent để chỉ cần $O(log e)$ bước.

Nếu bit cuối của `e` là 1, nhân `result` với `base`. Sau đó bình phương `base` và dịch exponent sang phải.

Trace $3^13 mod 100$, với $13 = 1101_2$:

#table(columns: (auto, auto, auto, auto, auto), align: center,
  [`exp`], [Bit cuối], [`base`], [`result` sau bước], [`base` sau bước],
  [13], [1], [3], [3], [9],
  [6], [0], [9], [3], [81],
  [3], [1], [81], [43], [61],
  [1], [1], [61], [23], [21],
)

```python
def mod_pow(base, exp, mod):
    result = 1
    base %= mod

    while exp > 0:
        if exp & 1:
            result = result * base % mod
        base = base * base % mod
        exp >>= 1

    return result
```

Time $O(log e)$ phép nhân modulo. Với `mod = 1`, kết quả luôn là 0. Với exponent bằng 0, kết quả toán học là 1 trước khi reduce modulo.

= Modular Inverse

== Định nghĩa

Modular inverse của `a` modulo `m` là `x` thỏa:

$ a x ≡ 1 (mod m) $

Inverse tồn tại khi và chỉ khi:

$ gcd(a,m) = 1 $

Ví dụ modulo 7, inverse của 3 là 5 vì `3 × 5 = 15 ≡ 1`.

#table(
  columns: (auto, auto, auto, auto, auto, auto, auto),
  align: center,
  [a], [1], [2], [3], [4], [5], [6],
  [inverse mod 7], [1], [4], [5], [2], [3], [6],
)

== Dùng Extended GCD

Nếu Extended Euclid trả về `ax + my = 1`, thì `x mod m` chính là inverse.

```python
def mod_inverse(a, mod):
    g, x, y = extended_gcd(a, mod)
    if g != 1:
        return None
    return x % mod
```

== Fermat's Little Theorem

Nếu `p` là prime và `p` không chia hết `a`:

$ a^(p-1) ≡ 1 (mod p) $

Do đó:

$ a^(-1) ≡ a^(p-2) (mod p) $

```python
def inverse_prime(a, p):
    return mod_pow(a, p - 2, p)
```

#note("Không dùng Fermat cho mọi modulus")[Công thức `a^(p-2)` chỉ dùng trực tiếp khi modulus là prime và `a` không chia hết modulus. Với modulus bất kỳ, kiểm tra `gcd(a,m)=1` và dùng Extended Euclid hoặc phương pháp phù hợp.]

== Euler's Theorem

Euler totient `phi(m)` là số integer trong `[1,m]` coprime với `m`.

Nếu `gcd(a,m)=1`:

$ a^phi(m) ≡ 1 (mod m) $

Fermat là trường hợp riêng khi `m` là prime, vì `phi(p)=p-1`.

= Prime và Factorization

== Kiểm tra prime bằng Trial Division

Nếu `n` là composite, tồn tại `a,b > 1` sao cho `n = ab`. Không thể đồng thời cả hai factor đều lớn hơn `sqrt(n)`. Vì vậy chỉ cần thử divisor đến `sqrt(n)`.

```python
def is_prime(n):
    if n < 2:
        return False
    if n % 2 == 0:
        return n == 2

    d = 3
    while d * d <= n:
        if n % d == 0:
            return False
        d += 2
    return True
```

Time $O(sqrt(n))$. Đây là phương pháp tốt cho một số nhỏ hoặc input không quá lớn. Nó không phù hợp cho hàng triệu primality query trên miền lớn.

== Sieve of Eratosthenes

Sieve tìm tất cả prime không vượt quá `N`.

Bắt đầu với mọi số từ 2 đến N được đánh dấu prime. Với mỗi prime `p`, đánh dấu các multiple của `p` là composite. Bắt đầu tại `p²` vì các multiple nhỏ hơn đã được đánh dấu bởi prime nhỏ hơn.

Trace với $N = 9$ (P: còn được xem là prime, ×: đã loại):

#table(columns: (auto,) + (1fr,) * 10, align: center,
  [n], [0], [1], [2], [3], [4], [5], [6], [7], [8], [9],
  [Start], [×], [×], [P], [P], [P], [P], [P], [P], [P], [P],
  [p = 2], [×], [×], [P], [P], [×], [P], [×], [P], [×], [P],
  [p = 3], [×], [×], [P], [P], [×], [P], [×], [P], [×], [×],
)

```python
def sieve(n):
    prime = [True] * (n + 1)
    if n >= 0:
        prime[0] = False
    if n >= 1:
        prime[1] = False

    p = 2
    while p * p <= n:
        if prime[p]:
            for x in range(p * p, n + 1, p):
                prime[x] = False
        p += 1

    return [x for x in range(2, n + 1) if prime[x]]
```

Time $O(N log log N)$ và space $O(N)$. Khi cần nhiều query trên cùng miền, preprocess một lần thường hiệu quả hơn trial division.

== Linear Sieve và Smallest Prime Factor

Linear Sieve đánh dấu mỗi composite đúng một lần thông qua prime nhỏ nhất của nó. Nó có thể tính `spf[x]`, tức smallest prime factor của `x`.

Sau khi có SPF, factorization của một số `x` được thực hiện bằng cách chia liên tục cho `spf[x]`.

#table(columns: (auto, auto, auto, auto, auto, auto), align: center,
  [`x`], [2], [3], [4], [5], [12],
  [`spf[x]`], [2], [3], [2], [5], [2],
  [Factorization], [$2$], [$3$], [$2^2$], [$5$], [$2^2 dot 3$],
)

```python
def linear_sieve(n):
    spf, primes = [0] * (n + 1), []
    for x in range(2, n + 1):
        if spf[x] == 0:
            spf[x] = x
            primes.append(x)
        for p in primes:
            if p > spf[x] or p * x > n:
                break
            spf[p * x] = p
    return spf, primes
```

```python
def factorize(x, spf):
    result = []
    while x > 1:
        p = spf[x]
        exponent = 0
        while x % p == 0:
            x //= p
            exponent += 1
        result.append((p, exponent))
    return result
```

== Segmented Sieve

Nếu cần prime trong một interval `[L,R]` rất lớn nhưng `R-L` nhỏ, không cần cấp phát `R+1` boolean.

1. Tạo prime nhỏ hơn hoặc bằng `sqrt(R)`.
2. Tạo mảng đánh dấu có độ dài `R-L+1`.
3. Với mỗi prime `p`, đánh dấu multiple của `p` trong interval.
4. Bắt đầu tại `max(p², ceil(L/p)×p)`.
5. Những vị trí chưa bị đánh dấu là prime, ngoại trừ số nhỏ hơn 2.

Segmented Sieve giúp xử lý interval lớn với memory tỷ lệ độ dài interval.

```python
from math import isqrt

def segmented_sieve(low, high):
    mark = [x >= 2 for x in range(low, high + 1)]
    for p in sieve(isqrt(high)):
        start = max(p * p, (low + p - 1) // p * p)
        for x in range(start, high + 1, p):
            mark[x - low] = False
    return [low + i for i, ok in enumerate(mark) if ok]
```

== Prime Factorization và Divisor Count

Nếu:

$ n = p_1^(e_1) p_2^(e_2) ... p_k^(e_k) $

thì số positive divisor là:

$ d(n) = (e_1+1)(e_2+1)...(e_k+1) $

Mỗi exponent của một divisor có thể chọn độc lập từ 0 đến `e_i`.

Tổng các positive divisor là:

$ sigma(n) = product((p_i^(e_i+1)-1)/(p_i-1)) $

*Ví dụ $12 = 2^2 dot 3$:* $d(12) = 3 dot 2 = 6$ và $sigma(12) = 7 dot 4 = 28$.

#table(columns: (auto, auto, auto, auto), align: center,
  [], [$2^0$], [$2^1$], [$2^2$],
  [$3^0$], [1], [2], [4],
  [$3^1$], [3], [6], [12],
)

= Euler Totient và Arithmetic Functions

== Euler Totient

`phi(n)` đếm số integer `x` trong `[1,n]` sao cho `gcd(x,n)=1`.

Nếu prime factorization của `n` có các prime phân biệt `p1...pk`:

$ phi(n) = n product_(p | n) (1 - 1/p) $

Ví dụ:

$ phi(12) = 12 (1-1/2)(1-1/3) = 4 $

Các số trong `[1,12]` coprime với 12 là 1, 5, 7 và 11.

#table(columns: (auto,) + (1fr,) * 12, align: center, inset: 4pt,
  [$x$], [1], [2], [3], [4], [5], [6], [7], [8], [9], [10], [11], [12],
  [$gcd(x, 12)$], [1], [2], [3], [4], [1], [6], [1], [4], [3], [2], [1], [12],
)

```python
def phi(n):
    result, p = n, 2
    while p * p <= n:
        if n % p == 0:
            while n % p == 0:
                n //= p
            result -= result // p
        p += 1
    if n > 1:
        result -= result // n
    return result
```

== Multiplicative Functions

Một arithmetic function `f` là multiplicative nếu `f(ab)=f(a)f(b)` khi `gcd(a,b)=1`.

Một số function quan trọng:

- `phi(n)`: số residue coprime với n.
- `d(n)` hoặc `tau(n)`: số positive divisor.
- `sigma(n)`: tổng positive divisor.
- `mu(n)`: Möbius function.

Với prime power `p^k`:

- `phi(p^k) = p^k - p^(k-1)`.
- `d(p^k) = k+1`.
- `sigma(p^k) = 1+p+...+p^k`.
- `mu(p^k)=0` nếu `k >= 2`.

== Möbius Function

Möbius function:

- `mu(1)=1`.
- `mu(n)=0` nếu `n` chia hết cho bình phương của một prime.
- `mu(n)=(-1)^k` nếu `n` là tích của `k` prime phân biệt.

Möbius inversion biến một tổng trên divisor thành tổng đảo. Nó thường xuất hiện trong bài đếm số cặp coprime, primitive string hoặc cấu trúc có period.

= Chinese Remainder Theorem

== Congruence System

CRT kết hợp nhiều điều kiện residue:

- `x ≡ a1 (mod m1)`
- `x ≡ a2 (mod m2)`
- ...
- `x ≡ ak (mod mk)`

Nếu các modulus đôi một coprime, tồn tại một nghiệm duy nhất modulo tích các modulus.

$ cases(x equiv 2 space (mod 3), x equiv 3 space (mod 5)) quad arrow.r.double quad x equiv 8 space (mod 15) $

== Ví dụ

Tìm `x` sao cho:

- `x ≡ 2 (mod 3)`
- `x ≡ 3 (mod 5)`

Các số đồng dư 2 modulo 3 là `2,5,8,11,14,...`. Trong đó 8 đồng dư 3 modulo 5.

Vậy `x ≡ 8 (mod 15)`.

== Generalized CRT

Nếu các modulus không coprime, nghiệm không phải lúc nào cũng tồn tại. Với hai congruence:

- `x ≡ a (mod m)`
- `x ≡ b (mod n)`

Nghiệm tồn tại khi và chỉ khi:

`a ≡ b (mod gcd(m,n))`

Nếu tương thích, nghiệm là một residue modulo `lcm(m,n)`.

#flow([crt(a, m, b, n)],
  [Tính $g = gcd(m, n)$ và hệ số $p$ với $m p + n q = g$.],
  [Nếu $b - a$ không chia hết cho $g$, hệ vô nghiệm.],
  [Đặt $x = a + m k$ với $k = ((b - a) / g) p mod (n / g)$.],
  [Trả về $x mod "lcm"(m, n)$ và $"lcm"(m, n)$.],
)

```python
def crt(a, m, b, n):
    g, p, _ = extended_gcd(m, n)
    if (b - a) % g != 0:
        return None
    lcm_mn = m // g * n
    k = (b - a) // g * p % (n // g)
    return (a + m * k) % lcm_mn, lcm_mn
```

#note("Không giả định modulus coprime")[Một implementation chỉ dùng inverse của `m mod n` sẽ sai khi `gcd(m,n) != 1`. Generalized CRT phải kiểm tra tính tương thích trước khi ghép hai điều kiện.]

= Combinatorics

== Factorial và Binomial Coefficient

`C(n,k)` đếm số cách chọn `k` phần tử từ `n` phần tử không xét thứ tự.

$ C(n,k) = n! / (k!(n-k)!) $

Pascal recurrence:

$ C(n,k) = C(n-1,k-1) + C(n-1,k) $

#table(columns: (auto,) * 6, align: center,
  [$n \\ k$], [0], [1], [2], [3], [4],
  [0], [1], [], [], [], [],
  [1], [1], [1], [], [], [],
  [2], [1], [2], [1], [], [],
  [3], [1], [3], [3], [1], [],
  [4], [1], [4], [6], [4], [1],
)

== Factorial modulo prime

Nếu modulus `p` là prime và `n < p`, có thể precompute factorial và inverse factorial:

- `fact[i] = i! mod p`.
- `inv_fact[i] = (i!)^(-1) mod p`.

Khi đó mỗi query:

$ C(n,k) = "fact"[n] "inv_fact"[k] "inv_fact"[n-k] mod p $

Precompute $O(n)$, mỗi query $O(1)$.

```python
def build_factorials(n, p):            # p prime, n < p.
    fact = [1] * (n + 1)
    for i in range(1, n + 1):
        fact[i] = fact[i - 1] * i % p
    inv_fact = [1] * (n + 1)
    inv_fact[n] = mod_pow(fact[n], p - 2, p)
    for i in range(n, 0, -1):
        inv_fact[i - 1] = inv_fact[i] * i % p
    return fact, inv_fact
```

#note("Điều kiện quan trọng")[Công thức dùng inverse factorial theo Fermat cần factorial không chia hết cho prime modulus. Nếu `n >= p`, phải dùng Lucas theorem hoặc xử lý số mũ của prime.]

== Lucas Theorem

Với prime `p`, viết biểu diễn cơ số `p`:

- `n = n0 + n1 p + n2 p² + ...`
- `k = k0 + k1 p + k2 p² + ...`

Khi đó:

$ C(n,k) ≡ product_i C(n_i,k_i) (mod p) $

Nếu có một digit `k_i > n_i`, kết quả bằng 0. Lucas giúp tính binomial coefficient với `n` rất lớn khi modulus prime nhỏ.

```python
from math import comb

def lucas(n, k, p):
    result = 1
    while n or k:
        ni, ki = n % p, k % p
        if ki > ni:
            return 0
        result = result * comb(ni, ki) % p
        n //= p
        k //= p
    return result
```

*Ví dụ.* $C(10, 3) mod 7$: $10 = (13)_7$, $3 = (03)_7$, nên kết quả là $C(1,0) dot C(3,3) = 1$, đúng với $120 mod 7 = 1$.

== Inclusion-Exclusion

Inclusion-Exclusion đếm hợp các tập bằng cách cộng đơn, trừ giao đôi, cộng giao ba và tiếp tục luân phiên dấu.

Với hai tập:

$ |A union B| = |A| + |B| - |A inter B| $

Với nhiều tập, dùng subset parity. Bài toán đếm số integer trong `[1,N]` chia hết cho ít nhất một trong các prime `p_i` là ví dụ điển hình.

*Ví dụ.* Số integer trong $[1, 30]$ chia hết cho 2 hoặc 3 là $15 + 10 - 5 = 20$.

```python
def count_divisible(n, primes):        # primes đôi một khác nhau.
    total = 0
    for mask in range(1, 1 << len(primes)):
        product, bits = 1, 0
        for i, p in enumerate(primes):
            if mask >> i & 1:
                product *= p
                bits += 1
        total += n // product if bits % 2 else -(n // product)
    return total
```

= Primality và Factorization Nâng cao

== Miller-Rabin

Miller-Rabin là probabilistic primality test dựa trên modular exponentiation và phân tích `n-1 = d × 2^s` với `d` lẻ.

Một base `a` được thử bằng cách tính `a^d mod n` rồi liên tục bình phương. Nếu điều kiện cần thiết không thỏa, `n` chắc chắn là composite. Nếu qua nhiều base, `n` là probable prime với xác suất sai rất thấp trong mô hình random-base.

#flow([Miller-Rabin cho một base],
  [Nếu n < 2 hoặc n là even, xử lý riêng.],
  [Viết n - 1 = d × 2^s với d lẻ.],
  [Tính x = a^d mod n.],
  [Nếu x = 1 hoặc n - 1, base này không chứng minh n composite.],
  [Bình phương x tối đa s - 1 lần. Nếu gặp n - 1 thì pass base.],
  [Nếu không gặp n - 1, kết luận composite.],
)

Với miền integer giới hạn, có thể dùng một tập base cố định đã được chứng minh đủ để deterministic trong miền đó. Cần ghi rõ miền giá trị khi chọn base.

Với $n < 2^64$, dùng 12 prime đầu tiên (2 đến 37) làm base là đủ để test deterministic.

```python
def is_prime_mr(n):                    # Đúng với mọi n < 2^64.
    bases = (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37)
    if n < 2:
        return False
    for p in bases:
        if n % p == 0:
            return n == p
    d, s = n - 1, 0
    while d % 2 == 0:
        d //= 2
        s += 1
    for a in bases:
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True
```

== Pollard Rho

Pollard Rho tìm non-trivial factor của composite integer. Thuật toán sinh sequence giả ngẫu nhiên modulo `n` và dùng gcd của hiệu hai giá trị để phát hiện chu kỳ có chứa factor.

Nó thường kết hợp với Miller-Rabin:

1. Nếu `n` prime, đưa `n` vào factor list.
2. Nếu `n` composite, chạy Pollard Rho tìm factor `d`.
3. Đệ quy factorize `d` và `n/d`.
4. Sort kết quả hoặc gom exponent.

Pollard Rho hữu ích cho số 64-bit lớn hoặc semi-prime. Nó không thay thế Sieve/SPF khi cần factorize hàng loạt số nhỏ.

```python
import random
from math import gcd

def pollard_rho(n):                    # n là composite.
    if n % 2 == 0:
        return 2
    while True:
        c = random.randrange(1, n)
        x = y = random.randrange(n)
        d = 1
        while d == 1:
            x = (x * x + c) % n
            y = (y * y + c) % n
            y = (y * y + c) % n
            d = gcd(abs(x - y), n)
        if d != n:                     # d == n: thử lại với c khác.
            return d

def factor_large(n):
    if n == 1:
        return []
    if is_prime_mr(n):
        return [n]
    d = pollard_rho(n)
    return sorted(factor_large(d) + factor_large(n // d))
```

== Discrete Logarithm

Discrete logarithm tìm `x` sao cho:

$ g^x ≡ h (mod p) $

Baby-step Giant-step chia exponent thành hai phần, lưu một phía vào hash table và tìm match ở phía còn lại. Với group order khoảng `p`, time và memory thường là $O(sqrt(p))$.

```python
from math import isqrt

def discrete_log(g, h, p):             # p prime, g không chia hết cho p.
    m = isqrt(p) + 1
    baby, value = {}, 1
    for j in range(m):
        baby.setdefault(value, j)
        value = value * g % p
    factor = pow(g, (p - 2) * m, p)    # g^(-m)
    gamma = h % p
    for i in range(m):
        if gamma in baby:
            return i * m + baby[gamma]
        gamma = gamma * factor % p
    return None
```

*Ví dụ.* $3^x equiv 6 space (mod 7)$ có nghiệm nhỏ nhất $x = 3$, vì $27 equiv 6$.

= Lựa chọn thuật toán

#table(
  columns: (1.3fr, 1.2fr, 1fr),
  [Bài toán], [Công cụ], [Complexity tiêu biểu],
  [GCD], [Euclidean], [$O(log min(a,b))$],
  [Một primality query nhỏ], [Trial Division], [$O(sqrt(n))$],
  [Nhiều query đến N], [Sieve], [$O(N log log N)$ preprocess],
  [Factorize nhiều x ≤ N], [SPF], [Theo số prime factor có multiplicity],
  [Số trong interval lớn], [Segmented Sieve], [Theo interval length và primes đến $sqrt(R)$],
  [`a^e mod m`], [Binary Exponentiation], [$O(log e)$],
  [Modular inverse], [Extended GCD], [$O(log m)$],
  [Binomial query nhiều lần], [Factorial + inverse factorial], [$O(N)$ build, $O(1)$ query],
  [Coprime counting], [Totient hoặc Möbius], [Tùy miền và dạng query],
  [Prime test cho số lớn], [Miller-Rabin], [Số base × $O(log n)$ modular multiplications],
  [Factorization số lớn], [Pollard Rho], [Randomized, phụ thuộc factor],
)

= Correctness và Implementation Notes

== Boundary Conditions

- Prime bắt đầu từ 2. `0` và `1` không phải prime.
- `gcd(0,0)` cần convention rõ.
- `lcm(a,0)=0`.
- Modular inverse chỉ tồn tại khi `gcd(a,m)=1`.
- CRT với modulus không coprime cần compatibility check.
- Sieve phải xử lý `N < 2`.
- Trial division nên dùng điều kiện `d*d <= n` với kiểu đủ rộng.
- Factorization phải xử lý `n=1`.
- Factorial inverse modulo prime có điều kiện về `n` so với modulus.
- Modular subtraction cần normalize về residue không âm.

== Integer Overflow

Trong Python, integer tự mở rộng nhưng phép toán trên số rất lớn vẫn có chi phí theo số bit.

Trong Rust hoặc C++, tích hai `u64` có thể overflow trước khi modulo. Với hai operand `u64`, có thể dùng `u128` cho tích nếu miền đảm bảo phù hợp. Với miền lớn hơn, cần modular multiplication chuyên biệt.

== Checklist chọn công cụ

#flow([Chọn Number Theory tool],
  [Cần gcd hoặc lcm: Euclidean Algorithm.],
  [Cần nghiệm ax + by: Extended Euclid.],
  [Cần kiểm tra nhiều số nhỏ: Sieve.],
  [Cần factorize nhiều số trong miền N: SPF.],
  [Cần power modulo: Binary Exponentiation.],
  [Cần chia modulo: kiểm tra modular inverse.],
  [Cần ghép congruence: CRT hoặc Generalized CRT.],
  [Cần số học với n lớn: Miller-Rabin và Pollard Rho.],
)
