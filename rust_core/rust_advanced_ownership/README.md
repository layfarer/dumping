# ownership-advanced

| Bin | Nội dung |
|---|---|
| `o1_borrow` | Reborrow, two-phase borrow, NLL, `split_at_mut`, entry API |
| `o2_moves` | Partial move, `mem::replace`, `mem::take`, `Option::take` |
| `o3_shared` | `Rc`, `Weak`, `Cell`, `RefCell` |
| `o4_cow_drop` | `Cow` và drop order |

## Reborrow

```text
 v ◀── r: &mut Vec ◀── push_one(&mut *r)
       │               └─ active: r is frozen
       └─ usable again after the call returns
```

## NLL

```text
 let first = &v[0];     ─┐ borrow is live
 println!("{first}");   ─┘ last use, borrow ends
 v.push(3);             OK
```

## Lấy value ra khỏi `&mut self`

```text
 before           mem::replace(self, Idle)        after match
 self: Open{log}  self: Idle    tmp: Open{log}    self: Closed{log}
```

`Vec` chỉ move 3 word (pointer, length, capacity). Heap buffer giữ nguyên.

## Rc và Weak

```text
            strong
 root ───────────────▶ leaf
   ▲                    │
   └──── weak ──────────┘     weak does not keep root alive
```

Nếu cả hai chiều đều là `Rc` thì tạo reference cycle và memory bị leak.

## Chọn công cụ

```text
 need mutation through &T?
 ├── Copy or swap the whole value ──▶ Cell
 ├── need &mut to the inside      ──▶ RefCell (panics on conflict)
 └── across threads               ──▶ Mutex, RwLock, atomics
```

## Bài tập

1. Viết `get_or_insert` trả về reference bằng `get` rồi `insert`, đọc lỗi borrow checker, sau đó sửa bằng `entry`.
2. Đổi `Weak` thành `Rc` trong `o3_shared` và thêm `Drop` để thấy leak.
3. Tự implement linked list stack bằng `Option<Box<Node>>` và `take`.
