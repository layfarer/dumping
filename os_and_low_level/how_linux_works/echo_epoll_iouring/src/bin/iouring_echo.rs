use io_uring::{IoUring, opcode, squeue, types};
use std::collections::HashMap;
use std::io;
use std::net::TcpListener;
use std::os::fd::{AsRawFd, RawFd};

const ACCEPT: u64 = 1;
const RECV: u64 = 2;
const SEND: u64 = 3;

struct Conn {
    buf: Box<[u8; 4096]>, // Heap address stays stable while the kernel uses it.
    len: usize,
    sent: usize,
}

fn tag(op: u64, fd: RawFd) -> u64 {
    (op << 32) | fd as u64
}

fn push(ring: &mut IoUring, sqe: squeue::Entry) -> io::Result<()> {
    // Safety: every buffer outlives its request (one request per connection).
    while unsafe { ring.submission().push(&sqe) }.is_err() {
        ring.submit()?; // SQ is full, flush it first.
    }
    Ok(())
}

fn accept(fd: RawFd) -> squeue::Entry {
    opcode::Accept::new(types::Fd(fd), std::ptr::null_mut(), std::ptr::null_mut())
        .build()
        .user_data(tag(ACCEPT, fd))
}

fn recv(fd: RawFd, c: &mut Conn) -> squeue::Entry {
    opcode::Recv::new(types::Fd(fd), c.buf.as_mut_ptr(), c.buf.len() as u32)
        .build()
        .user_data(tag(RECV, fd))
}

fn send(fd: RawFd, c: &Conn) -> squeue::Entry {
    let rest = &c.buf[c.sent..c.len];
    opcode::Send::new(types::Fd(fd), rest.as_ptr(), rest.len() as u32)
        .flags(libc::MSG_NOSIGNAL)
        .build()
        .user_data(tag(SEND, fd))
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7002")?;
    let lfd = listener.as_raw_fd();
    let mut conns: HashMap<RawFd, Conn> = HashMap::new();
    let mut ring = IoUring::new(256)?;
    push(&mut ring, accept(lfd))?;

    loop {
        ring.submit_and_wait(1)?; // One syscall: submit and wait.
        let done: Vec<(u64, i32)> = ring
            .completion()
            .map(|c| (c.user_data(), c.result()))
            .collect();
        for (data, res) in done {
            let (op, fd) = (data >> 32, data as u32 as RawFd);
            if op == ACCEPT {
                if res >= 0 {
                    let mut c = Conn {
                        buf: Box::new([0; 4096]),
                        len: 0,
                        sent: 0,
                    };
                    push(&mut ring, recv(res, &mut c))?;
                    conns.insert(res, c);
                }
                push(&mut ring, accept(lfd))?;
                continue;
            }
            let Some(c) = conns.get_mut(&fd) else {
                continue;
            };
            if res <= 0 {
                conns.remove(&fd); // No request is in flight for this fd now.
                unsafe { libc::close(fd) };
                continue;
            }
            if op == RECV {
                c.len = res as usize;
                c.sent = 0;
            } else {
                c.sent += res as usize;
            }
            let next = if c.sent < c.len {
                send(fd, c)
            } else {
                recv(fd, c)
            };
            push(&mut ring, next)?;
        }
    }
}
