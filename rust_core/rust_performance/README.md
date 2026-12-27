# performance

Luôn đo bằng `--release`. Đo trước, tối ưu sau.

| Bin | Nội dung |
|---|---|
| `p1_alloc` | Pre-size và reuse buffer |
| `p2_cache` | Row-major so với column-major, AoS so với SoA |
| `p3_vectorize` | Phá dependency chain để dùng SIMD |

## Quy trình

```text
 measure ──▶ profile ──▶ form a hypothesis ──▶ change ONE thing ──▶ measure again
    ▲                                                                    │
    └────────────────────────────────────────────────────────────────────┘
```

## Memory hierarchy (bậc độ lớn)

```text
 registers   < 1 ns
 L1 cache    ~ 1 ns        cache line = 64 bytes on x86-64
 L2 cache    ~ 4 ns        (128 bytes on Apple Silicon)
 L3 cache    ~ 10-40 ns
 DRAM        ~ 100 ns
```

## Access order

```text
 matrix in memory: │ row 0 │ row 1 │ row 2 │ ...

 row-major    : ▶▶▶▶▶▶▶▶   uses every value of a loaded cache line
 column-major : ▶   ▶   ▶  jumps n * 8 bytes each step
```

## AoS và SoA

```text
 AoS  │m│ other 56 B │m│ other 56 B │     1 mass per 64 bytes
 SoA  │m│m│m│m│m│m│m│m│                   8 masses per 64 bytes
```

## Auto-vectorization

```text
 serial : ((((0 + x0) + x1) + x2) + x3)     each add waits for the previous one

 lanes  : l0 += x0   l1 += x1   ...   l7 += x7      independent, SIMD friendly
```

Float addition không có tính associative, nên compiler không tự đổi thứ tự. Trên data tổng quát, kết quả của hai cách có thể lệch nhau một chút.

## Lưu ý khi đọc số

- Kết quả phụ thuộc CPU, allocator và OS.
- `Vec::with_capacity` không phải lúc nào cũng nhanh hơn rõ rệt. Allocator có thể grow buffer lớn rất rẻ.
- `bench` trong project này chỉ để học. Đo nghiêm túc thì dùng `criterion` và tìm hotspot bằng `samply` hoặc `cargo flamegraph`.

## Bài tập

1. Thay đổi `N` trong `p2_cache` và tìm lúc column-major bắt đầu chậm hẳn.
2. Đổi số lane trong `sum_lanes` thành 1, 4, 16.
3. Viết benchmark cho false sharing với 2 thread và `repr(align(64))` (cần máy nhiều core).
