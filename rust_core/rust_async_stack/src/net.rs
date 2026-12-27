//! Non-blocking TCP wrapped into futures.

use std::{
    io::{self, Read, Write},
    net::SocketAddr,
    sync::Arc,
    task::Poll,
};

use mio::{Token, event::Source, net};

use crate::reactor::{Direction, Reactor};

pub struct Async<S: Source> {
    source: S,
    token: Token,
    reactor: Arc<Reactor>,
}

impl<S: Source> Async<S> {
    fn new(reactor: Arc<Reactor>, mut source: S) -> io::Result<Self> {
        let token = reactor.register(&mut source)?;
        Ok(Self {
            source,
            token,
            reactor,
        })
    }

    async fn perform<T>(
        &mut self,
        direction: Direction,
        mut op: impl FnMut(&mut S) -> io::Result<T>,
    ) -> io::Result<T> {
        std::future::poll_fn(|cx| {
            loop {
                match op(&mut self.source) {
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        self.reactor.set_io_waker(self.token, direction, cx.waker());
                        return Poll::Pending;
                    }
                    result => return Poll::Ready(result),
                }
            }
        })
        .await
    }
}

impl<S: Source> Drop for Async<S> {
    fn drop(&mut self) {
        self.reactor.deregister(&mut self.source, self.token);
    }
}

pub type TcpListener = Async<net::TcpListener>;
pub type TcpStream = Async<net::TcpStream>;

impl TcpListener {
    pub fn bind(reactor: Arc<Reactor>, addr: SocketAddr) -> io::Result<Self> {
        Self::new(reactor, net::TcpListener::bind(addr)?)
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.source.local_addr()
    }

    pub async fn accept(&mut self) -> io::Result<TcpStream> {
        let (stream, _) = self.perform(Direction::Read, |l| l.accept()).await?;
        Async::new(Arc::clone(&self.reactor), stream)
    }
}

impl TcpStream {
    pub async fn connect(reactor: Arc<Reactor>, addr: SocketAddr) -> io::Result<Self> {
        let mut stream = Async::new(reactor, net::TcpStream::connect(addr)?)?;
        stream
            .perform(Direction::Write, |s| {
                if let Some(e) = s.take_error()? {
                    return Err(e);
                }
                match s.peer_addr() {
                    Ok(_) => Ok(()),
                    Err(e) if e.kind() == io::ErrorKind::NotConnected => {
                        Err(io::ErrorKind::WouldBlock.into())
                    }
                    Err(e) => Err(e),
                }
            })
            .await?;
        Ok(stream)
    }

    pub async fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.perform(Direction::Read, |s| s.read(buf)).await
    }

    pub async fn write_all(&mut self, mut buf: &[u8]) -> io::Result<()> {
        while !buf.is_empty() {
            let n = self.perform(Direction::Write, |s| s.write(buf)).await?;
            if n == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            buf = &buf[n..];
        }
        Ok(())
    }
}

