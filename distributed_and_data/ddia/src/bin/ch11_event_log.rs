//! Ch10/11 - Derived data: an append-only event log is the source of truth.
//! databases, caches and indexes are *views* derived from it.
//!
//! Because the log is never rewritten, you can
//! (a) keep views up to date incrementally (stream processing)
//! (b) rebuild any view from scratch (batch processing)
//! including NEW views you though later.

use std::collections::BTreeMap;

#[derive(Debug)]
enum Event {
    Registered {
        user: &'static str,
        city: &'static str,
    },
    Moved {
        user: &'static str,
        city: &'static str,
    },
    Deleted {
        user: &'static str,
    },
}

/// A view is just a function folded over the log: state = fold(apply, events)
trait View {
    fn apply(&mut self, event: &Event);
}

/// View 1: current state, like a normal database table.
#[derive(Debug, Default, PartialEq)]
struct CurrentCity(BTreeMap<&'static str, &'static str>);

impl View for CurrentCity {
    fn apply(&mut self, event: &Event) {
        match event {
            Event::Registered { user, city } | Event::Moved { user, city } => {
                self.0.insert(user, city);
            }
            Event::Deleted { user } => {
                self.0.remove(user);
            }
        }
    }
}

/// View 2: full history. A current-state database throws this information away.
#[derive(Debug, Default)]
struct History(BTreeMap<&'static str, Vec<&'static str>>);

impl View for History {
    fn apply(&mut self, event: &Event) {
        match event {
            Event::Registered { user, city } | Event::Moved { user, city } => {
                self.0.entry(user).or_default().push(city);
            }
            Event::Deleted { user } => {
                self.0.entry(user).or_default().push("(deleted)");
            }
        }
    }
}

fn replay<V: View>(view: &mut V, log: &[Event]) {
    for event in log {
        view.apply(event);
    }
}

fn main() {
    let mut log: Vec<Event> = Vec::new();
    let mut live = CurrentCity::default();

    println!("=== stream processing: append events, update the view incrementally ===");
    let incoming = [
        Event::Registered {
            user: "ada",
            city: "London",
        },
        Event::Registered {
            user: "bob",
            city: "Paris",
        },
        Event::Moved {
            user: "ada",
            city: "Singapore",
        },
        Event::Deleted { user: "bob" },
    ];
    for event in incoming {
        live.apply(&event);
        println!("  {event:?}");
        log.push(event);
    }
    println!("current view: {live:?}");

    println!("\n=== batch reprocessing: rebuild the same view from scratch ===");
    let mut rebuilt = CurrentCity::default();
    replay(&mut rebuilt, &log);
    println!("rebuilt == incremental ? {}", rebuilt == live);

    println!("\n=== a new requirement appears later: 'where has each user lived' ===");
    let mut history = History::default();
    replay(&mut history, &log);
    println!("{history:?}");
    println!(
        "A current-state DB could not answer this. The log can, because nothing was overwritten."
    );
}
