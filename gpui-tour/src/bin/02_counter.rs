//! 02 - State + events: the core loop of GPUI.
//!
//! click -> listener mutates the view's state -> cx.notify() -> render() runs again
//! If you forget cx.notify(), the state changes but the screen does not.

use gpui::{
    App, Application, Bounds, ClickEvent, Context, SharedString, Stateful, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size,
};

struct Counter {
    count: i32,
}

/// Elements that handle clicks need an id, which is why this returns `Stateful<Div>`.
fn button(id: &'static str, label: impl Into<SharedString>) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .px_4()
        .py_2()
        .rounded_md()
        .bg(rgb(0x45475a))
        .hover(|style| style.bg(rgb(0x585b70)))
        .cursor_pointer()
        .child(label.into())
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .child(div().text_3xl().child(format!("{}", self.count)))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(button("dec", "-1").on_click(cx.listener(
                        // `cx.listener` turns a closure over `&mut Self` into an event handler.
                        |this: &mut Counter, _event: &ClickEvent, _window, cx| {
                            this.count -= 1;
                            cx.notify(); // "my state changed, re-render me"
                        },
                    )))
                    .child(button("inc", "+1").on_click(cx.listener(
                        |this: &mut Counter, _event: &ClickEvent, _window, cx| {
                            this.count += 1;
                            cx.notify();
                        },
                    )))
                    .child(button("reset", "reset").on_click(cx.listener(
                        |this: &mut Counter, _event: &ClickEvent, _window, cx| {
                            this.count = 0;
                            cx.notify();
                        },
                    ))),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(420.), px(280.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| cx.new(|_cx| Counter { count: 0 }),
        )
        .unwrap();
        cx.activate(true);
    });
}
