//! 03 - Components: `RenderOnce` + `#[derive(IntoElement)]`.
//!
//! A view (`Render`) is a long-lived Entity with state.
//! A component (`RenderOnce`) is a throwaway struct: built, rendered once, consumed.
//! Rule of thumb: state lives in views, components are just reusable pieces of UI.

use gpui::{
    App, Application, Bounds, ClickEvent, Context, IntoElement, SharedString, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

struct Todo {
    title: SharedString,
    done: bool,
}

/// A reusable component. Behaviour comes in as a callback ("props down, events up").
#[derive(IntoElement)]
struct TodoRow {
    ix: usize,
    title: SharedString,
    done: bool,
    on_toggle: Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
}

impl RenderOnce for TodoRow {
    // Note: `self` by value (consumed) and `&mut App`, not `Context<Self>`: no entity here.
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (mark, color) = if self.done {
            ("[x]", rgb(0x6c7086))
        } else {
            ("[  ]", rgb(0xcdd6f4))
        };
        let on_toggle = self.on_toggle;
        div()
            .id(("todo", self.ix)) // (name, index) makes a unique id per row
            .flex()
            .gap_2()
            .px_3()
            .py_1()
            .rounded_md()
            .text_color(color)
            .hover(|style| style.bg(rgb(0x313244)))
            .cursor_pointer()
            .on_click(move |event, window, cx| on_toggle(event, window, cx))
            .child(mark)
            .child(self.title)
    }
}

struct TodoList {
    todos: Vec<Todo>,
}

impl Render for TodoList {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let remaining = self.todos.iter().filter(|t| !t.done).count();

        // `.children(iter)` renders a list; each row gets its own listener closure.
        let rows = self.todos.iter().enumerate().map(|(ix, todo)| TodoRow {
            ix,
            title: todo.title.clone(),
            done: todo.done,
            on_toggle: Box::new(cx.listener(move |this: &mut TodoList, _: &ClickEvent, _, cx| {
                this.todos[ix].done = !this.todos[ix].done;
                cx.notify();
            })),
        });

        div()
            .flex()
            .flex_col()
            .gap_2()
            .size_full()
            .p_4()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .child(div().text_xl().child(format!("Todos ({remaining} left)")))
            .children(rows)
            .child(
                div()
                    .id("add")
                    .mt_2()
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(0x45475a))
                    .hover(|style| style.bg(rgb(0x585b70)))
                    .cursor_pointer()
                    .child("+ add task")
                    .on_click(cx.listener(|this: &mut TodoList, _: &ClickEvent, _, cx| {
                        let n = this.todos.len() + 1;
                        this.todos.push(Todo {
                            title: format!("Task {n}").into(),
                            done: false,
                        });
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(420.), px(420.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| {
                cx.new(|_cx| TodoList {
                    todos: vec![
                        Todo { title: "Read the GPUI README".into(), done: true },
                        Todo { title: "Build a counter".into(), done: false },
                        Todo { title: "Understand Entity<T>".into(), done: false },
                    ],
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
