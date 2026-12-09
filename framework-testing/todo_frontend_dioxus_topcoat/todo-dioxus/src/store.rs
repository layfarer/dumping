use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex, MutexGuard, PoisonError,
};

use crate::Todo;

const MAX_TITLE_CHARS: usize = 200;

static TODOS: Mutex<Vec<Todo>> = Mutex::new(Vec::new());
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn lock() -> MutexGuard<'static, Vec<Todo>> {
    TODOS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn add(title: &str) -> bool {
    let title: String = title.trim().chars().take(MAX_TITLE_CHARS).collect();
    if title.is_empty() {
        return false;
    }
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    lock().push(Todo {
        id,
        title,
        done: false,
    });
    true
}

pub fn toggle(id: u64) {
    if let Some(todo) = lock().iter_mut().find(|t| t.id == id) {
        todo.done = !todo.done;
    }
}

pub fn delete(id: u64) {
    lock().retain(|t| t.id != id);
}

pub fn list(query: &str) -> Vec<Todo> {
    let needle = query.trim().to_lowercase();
    lock()
        .iter()
        .filter(|t| needle.is_empty() || t.title.to_lowercase().contains(&needle))
        .cloned()
        .collect()
}
