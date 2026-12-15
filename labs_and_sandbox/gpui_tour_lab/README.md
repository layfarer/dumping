## Big picture

```
 Application ──run──▶ &mut App (cx)  ◀── "gốc" của MỌI state, GPUI sở hữu hết
                         │
                         ├─ Entity<Model>      state thuần, không có UI
                         └─ Entity<View>       state + impl Render
                                │
                                │ render() trả về cây Element (div, text, ...)
                                ▼
                       layout (flexbox) ──▶ paint ──▶ GPU

 click / phím ──▶ handler (cx.listener) ──▶ đổi state ──▶ cx.notify() ──▶ view đó render lại
```

5 ý cần nhớ:

1. **GPUI sở hữu state, bạn chỉ giữ handle.** `cx.new(|cx| Foo {..})` trả về `Entity<Foo>`. Muốn đọc: `entity.read(cx)`. Muốn sửa: `entity.update(cx, |foo, cx| ..)`. Không có `Rc<RefCell<T>>`; borrow checker được thoả qua `cx`.
2. **View vs Component.** View (`Render`) là Entity sống lâu, giữ state. Component (`RenderOnce`) là struct dùng một lần, chỉ để tái sử dụng UI. State nằm ở view.
3. **`render()` chạy lại mỗi khi view bị đánh dấu dirty**, và trả về cây element mới. Đổi state mà quên `cx.notify()` thì màn hình không đổi.
4. **Styling kiểu Tailwind** trên `div()`: `.flex().gap_2().p_4().bg(..).rounded_md().hover(..)`. Layout là flexbox.
5. **Keyboard đi qua Action**, không phải `on_key_down` rải rác: `keystroke → KeyBinding → Action → on_action`, và chỉ tới được view đang có focus. Đây cũng là cơ chế Zed dùng cho mọi shortcut.

### Các "context" hay gặp

| Type | Là gì | Khi nào gặp |
|---|---|---|
| `&mut App` | Gốc của mọi state, global | `Application::run`, `RenderOnce::render`, callback `on_click` |
| `&mut Context<T>` | `App` + "tôi đang là entity `T`" | `Render::render`, trong `entity.update` |
| `&mut Window` | Cửa sổ hiện tại (focus, size, ...) | `render`, handler |
| `WeakEntity<T>` + `&mut AsyncApp` | Handle yếu + context cho async | `cx.spawn(async move \|this, cx\| ..)` |

