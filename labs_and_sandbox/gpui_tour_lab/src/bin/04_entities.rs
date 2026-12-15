//! 04 - Entities: shared state, observe, and events.
//!
//! `Entity<T>` is a handle to a value owned by GPUI (think `Rc<RefCell<T>>`, but the
//! borrow rules are enforced through `cx`). Many views can hold the same handle.
//!
//! - cx.observe(&entity, ..)   : "tell me whenever it called cx.notify()"
//! - cx.subscribe(&entity, ..) : "tell me when it emitted this specific typed event"

use gpui::{
    App, Application, Bounds, ClickEvent, Context, Entity, EventEmitter, SharedString, Stateful,
    Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

// ---------- Model: plain state, no UI ----------

struct CounterModel {
    value: i32,
}

/// A typed event the model can emit.
struct Milestone(i32);

impl EventEmitter<Milestone> for CounterModel {}

impl CounterModel {
    fn increment(&mut self, cx: &mut Context<Self>) {
        self.value += 1;
        if self.value % 5 == 0 {
            cx.emit(Milestone(self.value)); // delivered to subscribers
        }
        cx.notify(); // delivered to observers
    }
}

// ---------- View 1: controls (writes to the model) ----------

struct Controls {
    model: Entity<CounterModel>,
}

impl Render for Controls {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().gap_2().child(button("inc", "+1").on_click(cx.listener(
            |this: &mut Controls, _: &ClickEvent, _window, cx| {
                // `entity.update` is the only way to get `&mut T` out of an Entity.
                this.model.update(cx, |model, cx| model.increment(cx));
            },
        )))
    }
}

// ---------- View 2: display (reads from the model) ----------

struct Display {
    model: Entity<CounterModel>,
    last_milestone: Option<i32>,
}

impl Display {
    fn new(model: Entity<CounterModel>, cx: &mut Context<Self>) -> Self {
        // Observe: re-render this view whenever the model notifies.
        cx.observe(&model, |_this, _model, cx| cx.notify()).detach();

        // Subscribe: react to a specific event type.
        cx.subscribe(&model, |this: &mut Display, _model, event: &Milestone, cx| {
            this.last_milestone = Some(event.0);
            cx.notify();
        })
        .detach();

        Self { model, last_milestone: None }
    }
}

impl Render for Display {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let value = self.model.read(cx).value; // `read` gives `&T`
        let milestone = match self.last_milestone {
            Some(n) => format!("last milestone: {n}"),
            None => "no milestone yet (every 5th click)".to_string(),
        };
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .child(div().text_3xl().child(format!("{value}")))
            .child(div().text_sm().text_color(rgb(0xa6adc8)).child(milestone))
    }
}

// ---------- Root: owns the model, composes both views ----------

struct Root {
    display: Entity<Display>,
    controls: Entity<Controls>,
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            // An Entity<V: Render> is itself an element: it renders as a child view.
            .child(self.display.clone())
            .child(self.controls.clone())
    }
}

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

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(420.), px(280.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| {
                let model = cx.new(|_cx| CounterModel { value: 0 });
                let display = cx.new(|cx| Display::new(model.clone(), cx));
                let controls = cx.new(|_cx| Controls { model });
                cx.new(|_cx| Root { display, controls })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
