mod store;

use serde::Deserialize;
use topcoat::{
    Result,
    asset::{Asset, AssetBundle, RouterBuilderAssetExt, asset},
    context::Cx,
    router::{
        RouterBuilderDiscoverExt,
        content::Form,
        error::{SeeOther, see_other},
        href, module_router, page, route,
    },
    runtime::{Event, RouterBuilderRuntimeExt, shard, signal},
    view::{View, class, component, view},
};

// Hashed, cache-friendly URL; `topcoat dev` bundles the file.
const STYLE: Asset = asset!("../assets/style.css");

#[tokio::main]
async fn main() {
    let router = module_router!()
        // Registers absolute-path routes (`/todos/...`) and shards.
        .discover()
        .assets(AssetBundle::load().expect("asset bundle missing: run via `topcoat dev`"))
        // Must come after application layers (we have none).
        .runtime()
        .build();

    topcoat::start(router).await.unwrap();
}

// ---------------------------------------------------------------------------
// Pages
// ---------------------------------------------------------------------------

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let (total, left) = store::counts();

    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Topcoat Todos"</title>
                <link rel="stylesheet" href=(STYLE)>
                topcoat::runtime::script()
            </head>
            <body>
                <main>
                    <h1>"Todos"</h1>
                    <p class="muted">(left) " of " (total) " remaining"</p>
                    add_form()
                    tasks()
                    help()
                </main>
            </body>
        </html>
    })
}

// ---------------------------------------------------------------------------
// Components
// ---------------------------------------------------------------------------

#[component]
async fn add_form(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <form method="post" action=(href!(add_todo)) class="add">
            <input
                type="text"
                name="title"
                placeholder="What needs doing?"
                aria-label="New todo"
                autocomplete="off"
                required=(true)
            >
            <button type="submit">"Add"</button>
        </form>
    })
}

/// Filter box + server-rendered list. The signal lives in the browser; the
/// shard below re-renders on the server whenever it changes.
#[component]
async fn tasks(cx: &Cx) -> Result<impl View> {
    let query = signal(cx, String::new);

    Ok(view! {
        <input
            type="search"
            placeholder="Filter..."
            aria-label="Filter todos"
            @input=$(|e: Event| query.set(e.target.value))
        >
        todo_list(query: $(query.get()))
    })
}

/// NOTE: shard endpoints are plain HTTP APIs and bypass page guards.
/// Treat `query` as untrusted input (here it is only used for filtering).
#[shard]
async fn todo_list(cx: &Cx, query: String) -> Result<impl View> {
    // Snapshot first: the mutex guard never crosses an await point.
    let todos = store::list(&query);

    Ok(view! {
        if todos.is_empty() {
            <p class="empty">"Nothing here."</p>
        } else {
            <ul class="todos">
                #[key(todo.id)]
                for todo in todos {
                    todo_row(id: todo.id, title: todo.title, done: todo.done)
                }
            </ul>
        }
    })
}

#[component]
async fn todo_row(cx: &Cx, id: u64, title: String, done: bool) -> Result<impl View> {
    let toggle_label = if done { "Undo" } else { "Done" };

    Ok(view! {
        <li class=(class!("todo", "done" if done else "open"))>
            <span class="title">(title)</span>
            <form method="post" action=(href!(toggle_todo))>
                <input type="hidden" name="id" value=(id)>
                <button type="submit">(toggle_label)</button>
            </form>
            <form method="post" action=(href!(delete_todo))>
                <input type="hidden" name="id" value=(id)>
                <button type="submit" class="danger">"Delete"</button>
            </form>
        </li>
    })
}

/// Pure client-side reactivity: `$(...)` is translated to JavaScript,
/// so toggling needs no server round-trip and no wasm.
#[component]
async fn help(cx: &Cx) -> Result<impl View> {
    let open = signal(cx, || false);

    Ok(view! {
        <button class="link" @click=$(|_e| open.set(!open.get()))>"How does this work?"</button>
        <p class="muted" :hidden=$(!open.get())>
            "Server-rendered Rust with Topcoat on tokio. Forms use Post/Redirect/Get; the filter is a shard."
        </p>
    })
}

// ---------------------------------------------------------------------------
// Mutations (Post/Redirect/Get)
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct NewTodo {
    title: String,
}

#[derive(Deserialize)]
struct TodoId {
    id: u64,
}

#[route(POST "/todos")]
async fn add_todo(cx: &Cx, Form(input): Form<NewTodo>) -> Result<SeeOther> {
    // Blank titles are silently ignored. The redirect still happens (Post/Redirect/Get).
    store::add(&input.title);
    Ok(see_other(href!(home).resolve(cx)))
}

#[route(POST "/todos/toggle")]
async fn toggle_todo(cx: &Cx, Form(input): Form<TodoId>) -> Result<SeeOther> {
    store::toggle(input.id);
    Ok(see_other(href!(home).resolve(cx)))
}

#[route(POST "/todos/delete")]
async fn delete_todo(cx: &Cx, Form(input): Form<TodoId>) -> Result<SeeOther> {
    store::delete(input.id);
    Ok(see_other(href!(home).resolve(cx)))
}
