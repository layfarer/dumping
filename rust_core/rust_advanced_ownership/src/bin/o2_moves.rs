//! Partial moves and moving values out from behind `&mut`.

use std::mem;

struct User {
    name: String,
    email: String,
    id: u32,
}

#[derive(Debug)]
#[allow(dead_code)] // fields are only read through `Debug`
enum Connection {
    Idle,
    Open { log: Vec<String> },
    Closed { log: Vec<String> },
}

impl Connection {
    fn close(&mut self) {
        // We only have `&mut self`, so take the value and leave a placeholder
        *self = match mem::replace(self, Self::Idle) {
            Self::Open { log } => Self::Closed { log }, // moved, not cloned
            other => other,
        };
    }
}

fn main() {
    let user = User {
        name: "An".into(),
        email: "an@example.com".into(),
        id: 7,
    };
    let name = user.name; // partial move
    println!("{name} {} {}", user.email, user.id); // other fields are still alive

    let mut connection = Connection::Open {
        log: vec!["hello".into()],
    };
    connection.close();
    println!("{connection:?}");

    let mut pending = vec![1, 2, 3];
    let batch = mem::take(&mut pending); // leaves an empty Vec, no allocation
    println!("batch = {batch:?}, pending = {pending:?}");

    let mut slot = Some(String::from("token"));
    let token = slot.take();
    println!("token = {token:?}, slot = {slot:?}");
}
