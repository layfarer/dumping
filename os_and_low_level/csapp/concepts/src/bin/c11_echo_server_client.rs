use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::thread;

/// Manual echo loop. read returning 0 means the peer closed (EOF).
fn echo(mut conn: TcpStream) -> io::Result<()> {
    let mut buf = [0u8; 1024];
    loop {
        let n = conn.read(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        conn.write_all(&buf[..n])?; // write_all handles short writes
    }
}

fn echo_std(conn: TcpStream) -> io::Result<()> {
    let mut r = conn.try_clone()?;
    let mut w = conn;
    io::copy(&mut r, &mut w).map(|_| ())
}

fn main() -> io::Result<()> {
    // Port 0 lets the kernel pick a free port.
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    println!("listening on {addr}");

    // Server: one iterative accept, using the std version this time.
    let server = thread::spawn(move || -> io::Result<()> {
        let (conn, peer) = listener.accept()?; // connected descriptor
        println!("server: connection from {peer}");
        echo_std(conn)
    });

    // Client
    let mut client = TcpStream::connect(addr)?;
    client.write_all(b"hello over tcp")?;
    client.shutdown(Shutdown::Write)?; // half-close, so the server sees EOF
    let mut reply = String::new();
    client.read_to_string(&mut reply)?;
    println!("client got: {reply}");

    server.join().unwrap()?;
    let _ = echo; // keep the manual version compiled, swap it in to compare
    Ok(())
}
