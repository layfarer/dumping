//! 05 - Actions, key bindings and focus.
//!
//! Keyboard input in GPUI is not "on_key_down everywhere". The flow is:
//!   keystroke -> KeyBinding (in a key context) -> Action -> on_action handler.
//! Actions are matched against the FOCUSED element and its ancestors, so focus matters.
//! (This is the same mechanism Zed uses for all of its shortcuts.)

use gpui::{
    App, Application, Bounds, Context, FocusHandle, Focusable, KeyBinding, Window, WindowBounds,
    WindowOptions, actions, div, prelude::*, px, rgb, size,
};

// Declares three unit-struct actions in the `demo` namespace (their names are "demo::Increment", ...).
actions!(demo, [Increment, Decrement, Reset]);

struct KeyDemo {
    count: i32,
    focus_handle: FocusHandle,
}

impl KeyDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            count: 0,
            focus_handle: cx.focus_handle(),
        }
    }
}

// Views that can receive focus implement `Focusable`.
impl Focusable for KeyDemo {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for KeyDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .key_context("KeyDemo") // name used by KeyBinding::new(.., Some("KeyDemo"))
            .track_focus(&self.focus_handle) // this element participates in focus
            .on_action(
                cx.listener(|this: &mut KeyDemo, _: &Increment, _window, cx| {
                    this.count += 1;
                    cx.notify();
                }),
            )
            .on_action(
                cx.listener(|this: &mut KeyDemo, _: &Decrement, _window, cx| {
                    this.count -= 1;
                    cx.notify();
                }),
            )
            .on_action(cx.listener(|this: &mut KeyDemo, _: &Reset, _window, cx| {
                this.count = 0;
                cx.notify();
            }))
            .flex()
            .flex_col()
            .gap_3()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .child(div().text_3xl().child(format!("{}", self.count)))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0xa6adc8))
                    .child("up / down: change   r: reset"),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        // Key bindings are global; the context string scopes them to views with that key_context.
        cx.bind_keys([
            KeyBinding::new("up", Increment, Some("KeyDemo")),
            KeyBinding::new("down", Decrement, Some("KeyDemo")),
            KeyBinding::new("r", Reset, Some("KeyDemo")),
        ]);

        let bounds = Bounds::centered(None, size(px(420.), px(280.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(KeyDemo::new);
                // Without focus, no action would ever reach the view.
                window.focus(&view.focus_handle(cx));
                view
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
