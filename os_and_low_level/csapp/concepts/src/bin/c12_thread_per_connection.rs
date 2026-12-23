use std::io;
use std::net::{TcpListener, TcpStream};
use std::thread;

fn echo(conn: TcpStream) -> io::Result<()> {
    let mut r = conn.try_clone()?;
    let mut w = conn;
    io::copy(&mut r, &mut w).map(|_| ())
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7000")?;
    println!("try: nc 127.0.0.1 7000 (open several terminals)");
    for conn in listener.incoming() {
        let conn = conn?;
        // The closure takes ownership (move). Dropping the stream at the end closes the fd,
        // and dropping the JoinHandle detaches the thread.
        thread::spawn(move || {
            if let Err(e) = echo(conn) {
                eprintln!("echo error: {e}");
            }
        });
    }
    Ok(())
}
