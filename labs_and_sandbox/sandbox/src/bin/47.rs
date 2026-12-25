use std::sync::SyncView;
use std::sync::mpsc::{self, Receiver};
use std::thread;

struct Inbox {
    name: &'static str,
    receiver: SyncView<Receiver<u32>>,
}

impl Inbox {
    // Requires &mut self, which proves exclusive access at compile time
    fn recv(&mut self) -> Option<u32> {
        self.receiver.as_mut().recv().ok()
    }
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let mut inbox = Inbox {
        name: "jobs",
        receiver: SyncView::new(rx),
    };
    tx.send(42).expect("receiver is alive");

    // Many threads may hold &Inbox, but they can only reach `name`
    thread::scope(|s| {
        s.spawn(|| println!("{}", inbox.name));
        s.spawn(|| println!("{}", inbox.name));
    });

    // All shared borrows have ended, so &mut access is allowed again
    println!("{:?}", inbox.recv());
}
