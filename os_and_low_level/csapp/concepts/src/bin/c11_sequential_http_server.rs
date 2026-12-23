use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

fn handle(mut conn: TcpStream) -> io::Result<()> {
    // BufReader plays the role of RIO buffered read.
    let mut reader = BufReader::new(conn.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;

    // Request line: METHOD URI VERSION
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let uri = parts.next().unwrap_or("/");

    // Consume the request headers up to the blank line.
    // A separate buffer, so `method` and `uri` can keep borrowing `line`.
    let mut header = String::new();
    loop {
        header.clear();
        if reader.read_line(&mut header)? == 0 || header == "\r\n" {
            break;
        }
    }

    respond(&mut conn, method, uri)
}

// Same as `handle`, but uses `BufRead::lines` to skip the headers.
#[allow(dead_code)]
fn handle_std(mut conn: TcpStream) -> io::Result<()> {
    let mut reader = BufReader::new(conn.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;

    // Request line: METHOD URI VERSION
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let uri = parts.next().unwrap_or("/");

    // `lines()` strips "\r\n", so the blank line shows up as an empty string.
    for header in reader.lines() {
        if header?.is_empty() {
            break;
        }
    }

    respond(&mut conn, method, uri)
}

fn respond(conn: &mut TcpStream, method: &str, uri: &str) -> io::Result<()> {
    let (status, body) = if method == "GET" {
        ("200 OK", format!("hello from tiny, you asked for {uri}\n"))
    } else {
        (
            "501 Not Implemented",
            format!("method {method} is not implemented\n"),
        )
    };
    write!(
        conn,
        "HTTP/1.0 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    println!("try: curl -i http://127.0.0.1:8000/hello");
    for conn in listener.incoming() {
        // Swap `handle` for `handle_std` to try the other version.
        if let Err(e) = conn.and_then(handle) {
            eprintln!("connection error: {e}"); // keep serving after a bad client
        }
    }
    Ok(())
}
