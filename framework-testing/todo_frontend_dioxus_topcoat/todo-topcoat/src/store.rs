//! In-memory todo store.
//!
//! A process-wide `static` keeps the demo free of external services.
//! Swap this module for a real database (e.g. Toasty + SQLite) later;
//! the rest of the app only talks to the functions below.

use std::sync::{
    Mutex, MutexGuard, PoisonError,
    atomic::{AtomicU64, Ordering},
};

const MAX_TITLE_CHARS: usize = 200;

#[derive(Debug, Clone)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

static TODOS: Mutex<Vec<Todo>> = Mutex::new(Vec::new());
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Lock the store. A poisoned lock is still usable for this simple data.
/// The guard must never be held across an `.await`.
fn lock() -> MutexGuard<'static, Vec<Todo>> {
    TODOS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Add a todo. Returns `false` if the title is blank after trimming.
pub fn add(title: &str) -> bool {
    let title: String = title.trim().chars().take(MAX_TITLE_CHARS).collect();
    if title.is_empty() {
        return false;
    }
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    lock().push(Todo { id, title, done: false });
    true
}

/// Flip the `done` flag of a todo.
pub fn toggle(id: u64) {
    if let Some(todo) = lock().iter_mut().find(|t| t.id == id) {
        todo.done = !todo.done;
    }
}

/// Remove a todo.
pub fn delete(id: u64) {
    lock().retain(|t| t.id != id);
}

/// Case-insensitive substring filter; an empty query returns everything.
pub fn list(query: &str) -> Vec<Todo> {
    let needle = query.trim().to_lowercase();
    lock()
        .iter()
        .filter(|t| needle.is_empty() || t.title.to_lowercase().contains(&needle))
        .cloned()
        .collect()
}

/// Returns `(total, remaining)`.
pub fn counts() -> (usize, usize) {
    let todos = lock();
    let left = todos.iter().filter(|t| !t.done).count();
    (todos.len(), left)
}
