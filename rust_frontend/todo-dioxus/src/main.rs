use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "server")]
mod store;

const STYLE: Asset = asset!("/assets/style.css");

/// Shared between client and server: serialized over the server-function boundary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

fn main() {
    // On the client this hydrates the page; on the server it starts axum.
    dioxus::launch(App);
}

// ---------------------------------------------------------------------------
// Server functions (bodies only exist in the `server` build)
// ---------------------------------------------------------------------------

#[server]
async fn list_todos(query: String) -> Result<Vec<Todo>, ServerFnError> {
    Ok(store::list(&query))
}

#[server]
async fn add_todo(title: String) -> Result<bool, ServerFnError> {
    // server functions are public HTTP endpoints; always validate input here.
    Ok(store::add(&title))
}

#[server]
async fn toggle_todo(id: u64) -> Result<(), ServerFnError> {
    store::toggle(id);
    Ok(())
}

#[server]
async fn delete_todo(id: u64) -> Result<(), ServerFnError> {
    store::delete(id);
    Ok(())
}

// ---------------------------------------------------------------------------
// UI
// ---------------------------------------------------------------------------

#[component]
fn App() -> Element {
    let mut title = use_signal(String::new);
    let mut query = use_signal(String::new);
    let mut help_open = use_signal(|| false);

    // Reading `query()` inside the future subscribes to it: the resource
    // re-runs automatically whenever the filter changes.
    let mut todos = use_resource(move || async move { list_todos(query()).await });

    rsx! {
        document::Stylesheet { href: STYLE }
        main {
            h1 { "Todos" }

            form {
                class: "add",
                onsubmit: move |evt| {
                    evt.prevent_default();
                    let value = title();
                    spawn(async move {
                        if let Ok(true) = add_todo(value).await {
                            title.set(String::new());
                            todos.restart();
                        }
                    });
                },
                input {
                    r#type: "text",
                    placeholder: "What needs doing?",
                    aria_label: "New todo",
                    autocomplete: "off",
                    required: true,
                    value: "{title}",
                    oninput: move |e| title.set(e.value()),
                }
                button { r#type: "submit", "Add" }
            }

            input {
                r#type: "search",
                placeholder: "Filter...",
                aria_label: "Filter todos",
                value: "{query}",
                oninput: move |e| query.set(e.value()),
            }

            match &*todos.read_unchecked() {
                None => rsx! { p { class: "muted", "Loading..." } },
                Some(Err(e)) => rsx! { p { class: "error", "Error: {e}" } },
                Some(Ok(items)) if items.is_empty() => rsx! { p { class: "empty", "Nothing here." } },
                Some(Ok(items)) => rsx! {
                    ul { class: "todos",
                        for todo in items.iter() {
                            TodoRow {
                                key: "{todo.id}",
                                todo: todo.clone(),
                                on_change: move |_| todos.restart(),
                            }
                        }
                    }
                },
            }

            button {
                class: "link",
                onclick: move |_| help_open.toggle(),
                "How does this work?"
            }
            if help_open() {
                p { class: "muted",
                    "Dioxus fullstack: the UI compiles to wasm, `#[server]` functions run on axum, "
                    "and the filter re-queries the server through a signal-driven resource."
                }
            }
        }
    }
}

#[component]
fn TodoRow(todo: Todo, on_change: EventHandler<()>) -> Element {
    let id = todo.id;
    let (row_class, toggle_label) = if todo.done {
        ("todo done", "Undo")
    } else {
        ("todo open", "Done")
    };

    rsx! {
        li { class: row_class,
            span { class: "title", "{todo.title}" }
            button {
                onclick: move |_| {
                    spawn(async move {
                        let _ = toggle_todo(id).await;
                        on_change.call(());
                    });
                },
                "{toggle_label}"
            }
            button {
                class: "danger",
                onclick: move |_| {
                    spawn(async move {
                        let _ = delete_todo(id).await;
                        on_change.call(());
                    });
                },
                "Delete"
            }
        }
    }
}
