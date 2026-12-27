# memory-layout

| Bin | Nội dung |
|---|---|
| `m1_padding` | Size, alignment, `repr(C)` so với default |
| `m2_niche` | Niche optimization của enum |
| `m3_fat_pointers` | Thin pointer, fat pointer, `Vec` |

## Padding

```text
 Ordered (repr(C)), size 24
 offset 0        8               16      18           24
        │a│ pad 7 │       b       │  c   │   pad 6    │

 Reordered (default), observed size 16
 offset 0               8       10 11        16
        │       b       │   c   │a│  pad 5   │
```

Layout default **không được đảm bảo** và có thể đổi giữa các version compiler. Cần layout cố định (FFI, file format) thì dùng `repr(C)`.

## Niche

```text
 Box<u64>         : pointer is never null
 Option<Box<u64>> : None is stored as null, so no tag is needed

 u32              : every bit pattern is valid
 Option<u32>      : │tag│pad│ value │   8 bytes
```

## Fat pointer và Vec

```text
 &[T]      │ ptr │ len │
 &dyn Tr   │ ptr │ vtable ptr │ ──▶ │ drop │ size │ align │ methods │

 Vec<T> (stack)                     heap
 │ ptr ─┼─ len ─┼─ cap │ ─────────▶ │ 1 │ 2 │ 3 │ 4 │   │   │
```

Thứ tự các field bên trong `Vec` trên sơ đồ chỉ mang tính minh họa.

## Bài tập

1. Thêm một field `u32` vào `Ordered` và đoán size trước khi chạy.
2. Đổi thứ tự field trong `Ordered` để size nhỏ nhất.
3. Box variant lớn nhất của một enum và đo lại size.
