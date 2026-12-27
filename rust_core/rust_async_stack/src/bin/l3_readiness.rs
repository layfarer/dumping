//! Lesson 3: the OS layer alone. No `Future`, no `async`, only readiness events.

use std::{io, time::Duration};

use mio::{Events, Interest, Poll, Token, net::TcpListener};

const LISTENER: Token = Token(0);

fn main() -> io::Result<()> {
    let mut poll = Poll::new()?;
    let mut events = Events::with_capacity(16);
    let mut listener = TcpListener::bind("127.0.0.1:0".parse().unwrap())?;
    poll.registry()
        .register(&mut listener, LISTENER, Interest::READABLE)?;

    // Nobody has connected yet
    let early = listener.accept().map(|_| ()).map_err(|e| e.kind());
    println!("accept before connect: {early:?}");

    let _client = std::net::TcpStream::connect(listener.local_addr()?)?;

    poll.poll(&mut events, Some(Duration::from_secs(1)))?;
    for event in events.iter() {
        println!(
            "event: token={:?} readable={}",
            event.token(),
            event.is_readable()
        );
        let (_, peer) = listener.accept()?; // we still do the I/O ourselves
        println!("accepted {peer}");
    }
    Ok(())
}
