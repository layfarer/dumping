//! LSM tree lưu key và value dạng byte.
//!
//! Bản này chạy đồng bộ, gộp toàn bộ SSTable khi compaction và giả định
//! mỗi thư mục chỉ được mở bởi một instance tại một thời điểm.

mod bloom;
mod compaction;
mod memtable;
mod sstable;
mod wal;

use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

use memtable::MemTable;
use sstable::SsTable;
use wal::Wal;

/// Lỗi của LSM tree.
#[derive(Debug, thiserror::Error)]
pub enum LsmError {
    /// Lỗi I/O.
    #[error("lỗi I/O: {0}")]
    Io(#[from] io::Error),
    /// File bị hỏng.
    #[error("file {path} bị hỏng tại offset {offset}")]
    Corrupt {
        /// File bị hỏng.
        path: PathBuf,
        /// Vị trí record lỗi.
        offset: u64,
    },
}

/// Kiểu `Result` của LSM tree.
pub type Result<T> = std::result::Result<T, LsmError>;

/// Cấu hình.
#[derive(Debug, Clone)]
pub struct Options {
    /// Flush khi MemTable đạt số byte này.
    pub memtable_limit: usize,
    /// Compaction khi số SSTable đạt ngưỡng này.
    pub compaction_threshold: usize,
    /// Gọi `fsync` sau mỗi write. An toàn hơn nhưng chậm hơn.
    pub sync_writes: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            memtable_limit: 4 << 20,
            compaction_threshold: 4,
            sync_writes: true,
        }
    }
}

/// LSM tree.
pub struct LsmTree {
    dir: PathBuf,
    options: Options,
    memtable: MemTable,
    wal: Wal,
    /// Thứ tự cũ đến mới.
    tables: Vec<SsTable>,
    next_id: u64,
}

impl LsmTree {
    /// Mở hoặc tạo store trong `dir`, rồi recovery từ WAL.
    pub fn open(dir: impl AsRef<Path>, options: Options) -> Result<Self> {
        let dir = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir)?;

        let mut ids = Vec::new();
        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            match path.extension().and_then(|e| e.to_str()) {
                // File tạm còn lại sau sự cố.
                Some("tmp") => fs::remove_file(&path)?,
                Some("sst") => {
                    let id = path.file_stem().and_then(|s| s.to_str());
                    ids.extend(id.and_then(|s| s.parse::<u64>().ok()));
                }
                _ => {}
            }
        }
        ids.sort_unstable();

        let tables = ids
            .iter()
            .map(|&id| SsTable::open(table_path(&dir, id)))
            .collect::<Result<Vec<_>>>()?;

        let mut memtable = MemTable::default();
        let wal = Wal::open(dir.join("wal.log"), |key, value| {
            memtable.insert(key, value)
        })?;
        sync_dir(&dir)?;

        Ok(Self {
            next_id: ids.last().map_or(1, |id| id + 1),
            dir,
            options,
            memtable,
            wal,
            tables,
        })
    }

    /// Ghi một cặp key và value.
    pub fn put(&mut self, key: &[u8], value: &[u8]) -> Result<()> {
        self.write(key, Some(value))
    }

    /// Xóa key bằng cách ghi tombstone.
    pub fn delete(&mut self, key: &[u8]) -> Result<()> {
        self.write(key, None)
    }

    // Nếu flush lỗi sau khi ghi WAL, write vẫn đã được lưu trong WAL.
    fn write(&mut self, key: &[u8], value: Option<&[u8]>) -> Result<()> {
        self.wal.append(key, value, self.options.sync_writes)?;
        self.memtable
            .insert(key.to_vec(), value.map(<[u8]>::to_vec));
        if self.memtable.size() >= self.options.memtable_limit {
            self.flush()?;
        }
        Ok(())
    }

    /// Đọc value mới nhất của key.
    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        if let Some(found) = self.memtable.get(key) {
            return Ok(found.cloned());
        }
        for table in self.tables.iter().rev() {
            if let Some(found) = table.get(key)? {
                return Ok(found);
            }
        }
        Ok(None)
    }

    /// Ghi MemTable thành SSTable mới.
    pub fn flush(&mut self) -> Result<()> {
        if self.memtable.is_empty() {
            return Ok(());
        }
        let path = table_path(&self.dir, self.next_id);
        let entries = self
            .memtable
            .iter()
            .map(|(k, v)| Ok((k.clone(), v.clone())));
        self.tables.extend(SsTable::write(path, entries)?);
        self.next_id += 1;
        // Chỉ xóa WAL khi SSTable đã nằm an toàn trên disk.
        self.wal.reset()?;
        self.memtable = MemTable::default();

        if self.tables.len() >= self.options.compaction_threshold {
            self.compact()?;
        }
        Ok(())
    }

    /// Gộp mọi SSTable thành một, bỏ version cũ và tombstone.
    pub fn compact(&mut self) -> Result<()> {
        if self.tables.len() < 2 {
            return Ok(());
        }
        let path = table_path(&self.dir, self.next_id);
        let merged = SsTable::write(path, compaction::merge(&self.tables, true)?)?;
        self.next_id += 1;

        let old = std::mem::take(&mut self.tables);
        self.tables.extend(merged);
        // Xóa từ cũ đến mới để tombstone luôn che được value cũ.
        for table in old {
            fs::remove_file(table.path())?;
            sync_dir(&self.dir)?;
        }
        Ok(())
    }

    /// Số SSTable hiện có.
    pub fn table_count(&self) -> usize {
        self.tables.len()
    }
}

fn table_path(dir: &Path, id: u64) -> PathBuf {
    dir.join(format!("{id:020}.sst"))
}

fn sync_dir(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}
