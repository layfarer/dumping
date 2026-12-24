use std::io::{self, ErrorKind};

const BUF_SIZE: usize = 512;

fn eof() -> io::Error {
    io::Error::new(ErrorKind::UnexpectedEof, "end of buffer")
}

pub struct BytePacketBuffer {
    pub buf: [u8; BUF_SIZE],
    pub pos: usize,
}

impl BytePacketBuffer {
    pub fn new() -> Self {
        Self {
            buf: [0; BUF_SIZE],
            pos: 0,
        }
    }

    fn pos(&self) -> usize {
        self.pos
    }

    fn step(&mut self, steps: usize) {
        self.pos += steps;
    }

    fn seek(&mut self, pos: usize) {
        self.pos = pos;
    }

    fn read(&mut self) -> io::Result<u8> {
        let res = self.get(self.pos)?;
        self.pos += 1;
        Ok(res)
    }

    fn get(&mut self, pos: usize) -> io::Result<u8> {
        self.buf.get(pos).copied().ok_or_else(eof)
    }

    fn get_range(&mut self, start: usize, len: usize) -> io::Result<&[u8]> {
        start
            .checked_add(len)
            .and_then(|end| self.buf.get(start..end))
            .ok_or_else(eof)
    }
}
