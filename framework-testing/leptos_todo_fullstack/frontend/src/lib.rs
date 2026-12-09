use gloo_net::http::Request;
use leptos::{mount::mount_to_body, prelude::*, task::spawn_local};
use serde::{Deserialize, Serialize};

const API: &str = "http://127.0.0.1:3000";

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Todo {
    id: i64,
    title: String,
    completed: bool,
}

#[component]
fn App() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (title, set_title) = signal(String::new());
    let (error, set_error) = signal(String::new());
    let (loading, set_loading) = signal(true);

    Effect::new(move |_| {
        spawn_local(async move {
            match Request::get(&format!("{API}/api/todos")).send().await {
                Ok(response) if response.ok() => match response.json::<Vec<Todo>>().await {
                    Ok(items) => set_todos.set(items),
                    Err(err) => set_error.set(format!("Invalid response: {err}")),
                },
                Ok(response) => set_error.set(format!("API error: {}", response.status())),
                Err(err) => set_error.set(format!("Could not reach API: {err}")),
            }
            set_loading.set(false);
        });
    });

    let add_todo = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let new_title = title.get_untracked().trim().to_string();
        if new_title.is_empty() {
            return;
        }

        spawn_local(async move {
            let body = serde_json::json!({"title": new_title });
            match Request::post(&format!("{API}/api/todos"))
                .json(&body)
            {
                Ok(request) => match request.send().await {
                    Ok(response) if response.ok() => match response.json::<Todo>().await {
                        Ok(todo) => {
                            set_todos.update(|items| items.insert(0, todo));
                            set_title.set(String::new());
                            set_error.set(String::new());
                        }
                        Err(err) => set_error.set(format!("Invalid response: {err}")),
                    },
                    Ok(response) => set_error.set(format!("API error: {}", response.status())),
                    Err(err) => set_error.set(format!("Request failed: {err}")),
                },
                Err(err) => set_error.set(format!("Could not create request: {err}")),
            }
        });
    };

    let toggle = move |id: i64| {
        spawn_local(async move {
            match Request::patch(&format!("{API}/api/todos/{id}")).send().await {
                Ok(response) if response.ok() => match response.json::<Todo>().await {
                    Ok(updated) => set_todos.update(|items| {
                        if let Some(item) = items.iter_mut().find(|item| item.id == id) {
                            *item = updated;
                        }
                    }),
                    Err(err) => set_error.set(format!("Invalid response: {err}")),
                },
                Ok(response) => set_error.set(format!("API error: {}", response.status())),
                Err(err) => set_error.set(format!("Request failed: {err}")),
            }
        });
    };

    let delete = move |id: i64| {
        spawn_local(async move {
            match Request::delete(&format!("{API}/api/todos/{id}"))
                .send()
                .await
            {
                Ok(response) if response.ok() => {
                    set_todos.update(|items| items.retain(|item| item.id != id));
                    set_error.set(String::new());
                }
                Ok(response) => set_error.set(format!("API error: {}", response.status())),
                Err(err) => set_error.set(format!("Request failed: {err}")),
            }
        });
    };

    let remaining = move || todos.get().iter().filter(|todo| !todo.completed).count();

    view! {
        <main>
            <div class="eyebrow">"FULL-STACK RUST / LEPTOS"</div>
            <h1>"Things to do."</h1>
            <p class="subtitle">"A tiny app, from browser to database, written in Rust."</p>

            <form on:submit=add_todo>
                <input
                    type="text"
                    placeholder="What needs to get done?"
                    prop:value=title
                    on:input=move |ev| set_title.set(event_target_value(&ev))
                />
                <button type="submit">"Add task"</button>
            </form>

            <p class="error">{move || error.get()}</p>

            <section class="panel">
                {move || {
                    if loading.get() {
                        view! { <div class="empty">"Loading tasks..."</div> }.into_any()
                    } else if todos.get().is_empty() {
                        view! { <div class="empty">"No tasks yet. Add your first one above."</div> }.into_any()
                    } else {
                        view! {
                            <For
                                each=move || todos.get()
                                key=|todo| (todo.id, todo.completed)
                                children=move |todo| {
                                    let id = todo.id;
                                    let completed = todo.completed;
                                    view! {
                                        <div class="todo" class:done=completed>
                                            <input
                                                class="toggle"
                                                type="checkbox"
                                                prop:checked=completed
                                                on:change=move |_| toggle(id)
                                            />
                                            <span class="todo-title">{todo.title}</span>
                                            <button class="delete" on:click=move |_| delete(id)>"Delete"</button>
                                        </div>
                                    }
                                }
                            />
                        }.into_any()
                    }
                }}
            </section>

            <div class="meta">
                <span>{move || format!("{} tasks left", remaining())}</span>
                <span>"Leptos + Axum + SQLx"</span>
            </div>
        </main>
    }
}

pub fn mount_app() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
