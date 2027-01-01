//! SSTable bất biến. Sparse index và Bloom filter được dựng lại khi mở file.

use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

use super::{
    bloom::Bloom,
    memtable::Value,
    sync_dir,
    wal::{encode, Next, Reader},
    LsmError, Result,
};

/// Cứ 16 record lưu một mục trong sparse index.
const INDEX_EVERY: usize = 16;

pub(super) struct SsTable {
    path: PathBuf,
    index: Vec<(Vec<u8>, u64)>,
    bloom: Bloom,
}

impl SsTable {
    pub fn open(path: PathBuf) -> Result<Self> {
        let mut reader = Reader::open(&path, 0)?;
        let mut index = Vec::new();
        let mut keys = Vec::new();
        loop {
            let offset = reader.offset;
            match reader.read_record()? {
                Next::Record(key, _) => {
                    if keys.len() % INDEX_EVERY == 0 {
                        index.push((key.clone(), offset));
                    }
                    keys.push(key);
                }
                Next::End => break,
                // SSTable được ghi trọn vẹn trước khi rename.
                Next::Torn => return Err(LsmError::Corrupt { path, offset }),
            }
        }
        let mut bloom = Bloom::new(keys.len(), 0.01);
        keys.iter().for_each(|k| bloom.add(k));
        Ok(Self { path, index, bloom })
    }

    /// Ghi các entry đã sorted. Trả về `None` nếu không có entry nào.
    pub fn write(
        path: PathBuf,
        entries: impl Iterator<Item = Result<(Vec<u8>, Value)>>,
    ) -> Result<Option<Self>> {
        let tmp = path.with_extension("tmp");
        let mut writer = BufWriter::new(File::create(&tmp)?);
        let mut count = 0;
        for entry in entries {
            let (key, value) = entry?;
            writer.write_all(&encode(&key, value.as_deref())?)?;
            count += 1;
        }
        writer.flush()?;
        writer.get_ref().sync_all()?;
        if count == 0 {
            fs::remove_file(&tmp)?;
            return Ok(None);
        }
        fs::rename(&tmp, &path)?;
        if let Some(dir) = path.parent() {
            sync_dir(dir)?;
        }
        Self::open(path).map(Some)
    }

    /// `None`: không có key. `Some(None)`: tombstone.
    pub fn get(&self, key: &[u8]) -> Result<Option<Value>> {
        if !self.bloom.may_contain(key) {
            return Ok(None);
        }
        let block = self.index.partition_point(|(k, _)| k.as_slice() <= key);
        let Some((_, start)) = block.checked_sub(1).map(|i| &self.index[i]) else {
            return Ok(None);
        };
        let mut reader = Reader::open(&self.path, *start)?;
        while let Next::Record(k, value) = reader.read_record()? {
            match k.as_slice().cmp(key) {
                std::cmp::Ordering::Less => {}
                std::cmp::Ordering::Equal => return Ok(Some(value)),
                std::cmp::Ordering::Greater => break,
            }
        }
        Ok(None)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}
