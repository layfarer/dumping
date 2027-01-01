use std::collections::HashMap;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, RawFd};

struct Conn {
    stream: TcpStream,
    pending: Vec<u8>, // Bytes not yet written back.
}

fn ctl(ep: RawFd, op: i32, fd: RawFd, events: i32) -> io::Result<()> {
    let mut ev = libc::epoll_event {
        events: events as u32,
        u64: fd as u64,
    };
    if unsafe { libc::epoll_ctl(ep, op, fd, &mut ev) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

// Returns false when the connection must be closed.
fn drive(c: &mut Conn) -> bool {
    let mut buf = [0u8; 4096];
    if c.pending.is_empty() {
        match c.stream.read(&mut buf) {
            Ok(0) => return false, // Peer closed.
            Ok(n) => c.pending.extend_from_slice(&buf[..n]),
            Err(e) if e.kind() == ErrorKind::WouldBlock => return true,
            Err(_) => return false,
        }
    }
    match c.stream.write(&c.pending) {
        Ok(n) => {
            c.pending.drain(..n); // Keep the unwritten tail.
            true
        }
        Err(e) => e.kind() == ErrorKind::WouldBlock,
    }
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7001")?;
    listener.set_nonblocking(true)?;
    let lfd = listener.as_raw_fd();
    let ep = unsafe { libc::epoll_create1(libc::EPOLL_CLOEXEC) };
    if ep < 0 {
        return Err(io::Error::last_os_error());
    }
    ctl(ep, libc::EPOLL_CTL_ADD, lfd, libc::EPOLLIN)?;

    let mut conns: HashMap<RawFd, Conn> = HashMap::new();
    let mut events = [libc::epoll_event { events: 0, u64: 0 }; 64];
    loop {
        let n = unsafe { libc::epoll_wait(ep, events.as_mut_ptr(), 64, -1) };
        if n < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == ErrorKind::Interrupted {
                continue;
            }
            return Err(e);
        }
        for ev in &events[..n as usize] {
            let fd = ev.u64 as RawFd;
            if fd == lfd {
                while let Ok((stream, _)) = listener.accept() {
                    stream.set_nonblocking(true)?;
                    let cfd = stream.as_raw_fd();
                    ctl(ep, libc::EPOLL_CTL_ADD, cfd, libc::EPOLLIN)?;
                    conns.insert(
                        cfd,
                        Conn {
                            stream,
                            pending: Vec::new(),
                        },
                    );
                }
                continue;
            }
            let Some(c) = conns.get_mut(&fd) else {
                continue;
            };
            if drive(c) {
                // Backpressure: stop reading until pending data is flushed.
                let want = if c.pending.is_empty() {
                    libc::EPOLLIN
                } else {
                    libc::EPOLLOUT
                };
                ctl(ep, libc::EPOLL_CTL_MOD, fd, want)?;
            } else {
                conns.remove(&fd); // Drop closes the fd and removes it from epoll.
            }
        }
    }
}
