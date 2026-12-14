//! 01 - The skeleton of every GUI app.
//!
//! Application -> open a window -> create a root view (an Entity) -> render() returns elements.
//! Styling uses Tailwind-like methods on `div()`: flex, gap_*, p_*, bg, text_*, rounded_*,...

use gpui::{
    App, Application, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};

/// A view is a plain Rust struct that holds state and implement `Render`.
struct Hello {
    name: SharedString, // SharedString = cheap-to-clone string, the usual text type in GPUI
}

impl Render for Hello {
    // render() runs whenever this view is marked as dirty (cx.notify()), not on a fixed timer.
    // It returns a fresh element tree each time. GPUI lays it out (flexbox) and paints it.
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .child(div().text_3xl().child(format!("Hello, {}", self.name)))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(div().size_8().rounded_md().bg(rgb(0xf38ba8)))
                    .child(div().size_8().rounded_md().bg(rgb(0xa6e3a1)))
                    .child(div().size_8().rounded_md().bg(rgb(0x89b4fa))),
            )
    }
}

fn main() {
    // `Application` owns the event loop. `run` gives up `&mut App`: the root of ALL state
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(480.), px(320.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            // `cx.new` creates an Entity<Hello>: GPUI owns the struct, we only hold a handle
            |_window, cx| {
                cx.new(|_cx| Hello {
                    name: "GPUI".into(),
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
