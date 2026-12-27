//! Lesson 4: the whole stack. An echo server and 3 clients on one thread.

use std::{io, time::Duration};

use async_stack::{
    Runtime,
    net::{TcpListener, TcpStream},
    time::{sleep, timeout},
};

async fn echo(mut stream: TcpStream) -> io::Result<()> {
    let mut buf = [0u8; 1024];
    loop {
        let n = stream.read(&mut buf).await?;
        if n == 0 {
            return Ok(()); // peer closed
        }
        stream.write_all(&buf[..n]).await?;
    }
}

async fn client(rt: Runtime, addr: std::net::SocketAddr, id: u64) -> io::Result<()> {
    // Higher ids send earlier, which shows the tasks really interleave
    sleep(rt.reactor(), Duration::from_millis(100 * (4 - id))).await;
    let mut stream = TcpStream::connect(rt.reactor(), addr).await?;
    let message = format!("hello from client {id}");
    stream.write_all(message.as_bytes()).await?;

    let mut reply = vec![0u8; message.len()];
    let mut filled = 0;
    while filled < reply.len() {
        match stream.read(&mut reply[filled..]).await? {
            0 => return Err(io::ErrorKind::UnexpectedEof.into()),
            n => filled += n,
        }
    }
    println!("client {id} got: {}", String::from_utf8_lossy(&reply));
    Ok(())
}

fn main() -> io::Result<()> {
    let rt = Runtime::new()?;
    rt.block_on(async {
        let mut listener = TcpListener::bind(rt.reactor(), "127.0.0.1:0".parse().unwrap())?;
        let addr = listener.local_addr()?;

        let server_rt = rt.clone();
        rt.spawn(async move {
            while let Ok(stream) = listener.accept().await {
                server_rt.spawn(async move {
                    if let Err(e) = echo(stream).await {
                        eprintln!("echo error: {e}");
                    }
                });
            }
        });

        let clients: Vec<_> = (1..=3)
            .map(|id| rt.spawn(client(rt.clone(), addr, id)))
            .collect();
        for handle in clients {
            handle.await?;
        }

        // Cancellation: the slow sleep is dropped when the timeout wins
        let slow = sleep(rt.reactor(), Duration::from_secs(60));
        let result = timeout(rt.reactor(), Duration::from_millis(100), slow).await;
        println!("timeout result: {result:?}");
        Ok(())
    })?
}
