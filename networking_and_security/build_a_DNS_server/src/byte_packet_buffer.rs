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

    #[inline(always)]
    fn pos(&self) -> usize {
        self.pos
    }

    pub fn seek(&mut self, pos: usize) {
        self.pos = pos;
    }

    pub fn read(&mut self) -> io::Result<u8> {
        let res = self.get(self.pos)?;
        self.pos += 1;
        Ok(res)
    }

    pub fn step(&mut self, steps: usize) {
        self.pos += steps;
    }

    pub fn get(&mut self, pos: usize) -> io::Result<u8> {
        self.buf.get(pos).copied().ok_or_else(eof)
    }

    pub fn get_range(&mut self, start: usize, len: usize) -> io::Result<&[u8]> {
        start
            .checked_add(len)
            .and_then(|end| self.buf.get(start..end))
            .ok_or_else(eof)
    }

    pub fn read_u16(&mut self) -> io::Result<u16> {
        Ok(u16::from_be_bytes([self.read()?, self.read()?]))
    }

    pub fn read_u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_be_bytes([
            self.read()?,
            self.read()?,
            self.read()?,
            self.read()?,
        ]))
    }

    pub fn read_qname(&mut self, outstr: &mut String) -> io::Result<()> {
        let mut pos = self.pos();

        let mut jumped = false;
        let max_jumps = 5;
        let mut jumps_done = 0;

        let mut delim = "";
        loop {
            if jumps_done > max_jumps {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("Limit of {max_jumps} jumps exceeded"),
                ));
            }

            let len = self.get(pos)?;
            // if len has the two MSB set, it represents a jump to some other offset.
            if len & 0xC0 == 0xC0 {
                if !jumped {
                    self.seek(pos + 2);
                }

                let b2 = self.get(pos + 1)? as u16;
                let offset = (((len as u16) ^ 0xC0) << 8) | b2;
                pos = offset as usize;

                jumped = true;
                jumps_done += 1;

                continue;
            } else {
                pos += 1;
                if len == 0 {
                    break;
                }
                outstr.push_str(delim);
                let str_buffer = self.get_range(pos, len as usize)?;
                outstr.push_str(&String::from_utf8_lossy(str_buffer).to_lowercase());
                delim = ".";
                pos += len as usize;
            }
        }

        if !jumped {
            self.seek(pos);
        }
        Ok(())
    }
}
