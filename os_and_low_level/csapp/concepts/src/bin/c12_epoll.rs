use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, RawFd};

fn epoll_add(ep: RawFd, fd: RawFd) {
    let mut ev = libc::epoll_event {
        events: libc::EPOLLIN as u32,
        u64: fd as u64,
    };
    let r = unsafe { libc::epoll_ctl(ep, libc::EPOLL_CTL_ADD, fd, &mut ev) };
    assert_eq!(r, 0, "epoll_ctl failed");
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7001")?;
    listener.set_nonblocking(true)?;
    let lfd = listener.as_raw_fd();

    let ep = unsafe { libc::epoll_create1(0) };
    assert!(ep >= 0);
    epoll_add(ep, lfd);

    let mut conns: HashMap<RawFd, TcpStream> = HashMap::new();
    let mut events = [libc::epoll_event { events: 0, u64: 0 }; 64];

    loop {
        // Block until at least one descriptor is ready.
        let n = unsafe { libc::epoll_wait(ep, events.as_mut_ptr(), events.len() as i32, -1) };
        if n < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(e);
        }

        for ev in &events[..n as usize] {
            let fd = { ev.u64 } as RawFd; // copy out of the packed struct

            if fd == lfd {
                // Listening descriptor ready: accept every pending connection.
                while let Ok((conn, peer)) = listener.accept() {
                    conn.set_nonblocking(true)?;
                    println!("new connection from {peer}");
                    epoll_add(ep, conn.as_raw_fd());
                    conns.insert(conn.as_raw_fd(), conn);
                }
            } else if let Some(conn) = conns.get_mut(&fd) {
                // Connected descriptor ready: this is one step of the state machine.
                let mut buf = [0u8; 1024];
                let keep = match conn.read(&mut buf) {
                    Ok(0) => false,                             // peer closed
                    Ok(n) => conn.write_all(&buf[..n]).is_ok(), // simplified, ignores a full send buffer
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => true,
                    Err(_) => false,
                };
                if !keep {
                    conns.remove(&fd); // dropping the stream closes the fd and removes it from epoll
                }
            }
        }
    }
}
