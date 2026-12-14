//! 06 - Async: the foreground and background executors.
//!
//! - cx.spawn(..)            : runs on the MAIN (UI) thread. May touch entities (via WeakEntity)
//! - cx.background_spawn(..) : runs on a thread pool. Must not touch UI state
//!
//! Pattern: do heavy work in the background, `await` the result in a foreground task,
//! then `update` the view and `cx.notify()`.

use std::time::Duration;

use gpui::{
    App, Application, Bounds, ClickEvent, Context, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};

fn slow_fib(n: u64) -> u64 {
    if n < 2 {
        n
    } else {
        slow_fib(n - 1) + slow_fib(n - 2)
    }
}

struct AsyncDemo {
    seconds: u64,
    computing: bool,
    result: Option<u64>,
}

impl AsyncDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        // A foreground task: ticks once per second. `this` is a WeakEntity, so the task
        // stops cleanly when the view is dropped (update() then returns Err).
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let alive = this.update(cx, |this, cx| {
                    this.seconds += 1;
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();

        Self {
            seconds: 0,
            computing: false,
            result: None,
        }
    }

    fn compute(&mut self, cx: &mut Context<Self>) {
        self.computing = true;
        self.result = None;
        cx.notify();

        // Heavy CPU work goes to the background pool, so the UI (and the clock) keep running.
        let task = cx.background_spawn(async move { slow_fib(40) });

        cx.spawn(async move |this, cx| {
            let value = task.await;
            this.update(cx, |this, cx| {
                this.computing = false;
                this.result = Some(value);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Render for AsyncDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = match (self.computing, self.result) {
            (true, _) => "computing fib(40) in the background...".to_string(),
            (false, Some(v)) => format!("fib(40) = {v}"),
            (false, None) => "press the button".to_string(),
        };
        div()
            .flex()
            .flex_col()
            .gap_4()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .child(div().text_3xl().child(format!("{}s", self.seconds)))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0xa6adc8))
                    .child("the clock never freezes"),
            )
            .child(
                div()
                    .id("compute")
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(0x45475a))
                    .hover(|style| style.bg(rgb(0x585b70)))
                    .cursor_pointer()
                    .child("compute fib(40)")
                    .on_click(cx.listener(|this: &mut AsyncDemo, _: &ClickEvent, _, cx| {
                        if !this.computing {
                            this.compute(cx);
                        }
                    })),
            )
            .child(div().child(status))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(460.), px(320.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| cx.new(AsyncDemo::new),
        )
        .unwrap();
        cx.activate(true);
    });
}
