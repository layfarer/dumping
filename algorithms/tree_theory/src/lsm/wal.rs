//! Write-ahead log và định dạng record dùng chung với SSTable.
//!
//! Record: `crc32 | flag | key_len | value_len | key | value`.

use std::{
    fs::{File, OpenOptions},
    io::{self, BufReader, Read, Write},
    path::{Path, PathBuf},
};

use super::{memtable::Value, LsmError, Result};

const HEADER: usize = 13;

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

pub(super) fn encode(key: &[u8], value: Option<&[u8]>) -> io::Result<Vec<u8>> {
    let too_big = |_| io::Error::new(io::ErrorKind::InvalidInput, "key hoặc value quá lớn");
    let key_len = u32::try_from(key.len()).map_err(too_big)?;
    let body = value.unwrap_or_default();
    let value_len = u32::try_from(body.len()).map_err(too_big)?;

    let mut out = vec![0; 4];
    out.push(u8::from(value.is_some()));
    out.extend_from_slice(&key_len.to_le_bytes());
    out.extend_from_slice(&value_len.to_le_bytes());
    out.extend_from_slice(key);
    out.extend_from_slice(body);
    let crc = crc32(&out[4..]);
    out[..4].copy_from_slice(&crc.to_le_bytes());
    Ok(out)
}

/// Đọc lần lượt các record trong một file.
pub(super) struct Reader {
    inner: BufReader<File>,
    path: PathBuf,
    /// Offset ngay sau record hợp lệ cuối cùng.
    pub offset: u64,
    end: u64,
}

/// Kết quả đọc một record.
pub(super) enum Next {
    Record(Vec<u8>, Value),
    End,
    /// Record cuối bị ghi dở.
    Torn,
}

impl Reader {
    pub fn open(path: &Path, start: u64) -> Result<Self> {
        let mut file = File::open(path)?;
        let end = file.metadata()?.len();
        io::Seek::seek(&mut file, io::SeekFrom::Start(start))?;
        Ok(Self {
            inner: BufReader::new(file),
            path: path.to_path_buf(),
            offset: start,
            end,
        })
    }

    pub fn read_record(&mut self) -> Result<Next> {
        let remaining = self.end - self.offset;
        if remaining == 0 {
            return Ok(Next::End);
        }
        if remaining < HEADER as u64 {
            return Ok(Next::Torn);
        }
        let mut record = vec![0; HEADER];
        self.inner.read_exact(&mut record)?;
        let number = |at: usize| u32::from_le_bytes(record[at..at + 4].try_into().expect("4 byte"));
        let (crc, key_len, value_len) = (number(0), number(5), number(9));
        let size = HEADER as u64 + u64::from(key_len) + u64::from(value_len);
        if size > remaining {
            return Ok(Next::Torn);
        }
        record.resize(size as usize, 0);
        self.inner.read_exact(&mut record[HEADER..])?;

        if crc32(&record[4..]) != crc {
            if size == remaining {
                return Ok(Next::Torn);
            }
            return Err(LsmError::Corrupt {
                path: self.path.clone(),
                offset: self.offset,
            });
        }
        let split = HEADER + key_len as usize;
        let value = (record[4] == 1).then(|| record[split..].to_vec());
        self.offset += size;
        Ok(Next::Record(record[HEADER..split].to_vec(), value))
    }
}

pub(super) struct Wal {
    file: File,
    len: u64,
}

impl Wal {
    /// Replay log, cắt bỏ record ghi dở ở cuối rồi mở để append.
    pub fn open(path: PathBuf, mut apply: impl FnMut(Vec<u8>, Value)) -> Result<Self> {
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        let mut reader = Reader::open(&path, 0)?;
        while let Next::Record(key, value) = reader.read_record()? {
            apply(key, value);
        }
        let len = reader.offset;
        file.set_len(len)?;
        file.sync_all()?;
        Ok(Self { file, len })
    }

    pub fn append(&mut self, key: &[u8], value: Option<&[u8]>, sync: bool) -> Result<()> {
        let record = encode(key, value)?;
        let written = self.file.write_all(&record).and_then(|()| {
            if sync {
                self.file.sync_data()
            } else {
                Ok(())
            }
        });
        if let Err(error) = written {
            // Bỏ phần ghi dở để record sau không nằm sau dữ liệu rác.
            self.file.set_len(self.len)?;
            return Err(error.into());
        }
        self.len += record.len() as u64;
        Ok(())
    }

    pub fn reset(&mut self) -> Result<()> {
        self.file.set_len(0)?;
        self.file.sync_all()?;
        self.len = 0;
        Ok(())
    }
}
