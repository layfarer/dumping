//! K-way merge các SSTable bằng heap.

use std::{cmp::Reverse, collections::BinaryHeap};

use super::{
    memtable::Value,
    sstable::SsTable,
    wal::{Next, Reader},
    Result,
};

/// Key nhỏ nhất ra trước. Cùng key thì bảng mới hơn ra trước.
type Item = Reverse<(Vec<u8>, Reverse<usize>, Value)>;

pub(super) struct Merge {
    readers: Vec<Reader>,
    heap: BinaryHeap<Item>,
    last_key: Option<Vec<u8>>,
    drop_tombstones: bool,
}

/// `tables` xếp từ cũ đến mới. `drop_tombstones` chỉ đúng với tầng đáy.
pub(super) fn merge(tables: &[SsTable], drop_tombstones: bool) -> Result<Merge> {
    let mut merge = Merge {
        readers: Vec::new(),
        heap: BinaryHeap::new(),
        last_key: None,
        drop_tombstones,
    };
    for (i, table) in tables.iter().enumerate() {
        merge.readers.push(Reader::open(table.path(), 0)?);
        merge.advance(i)?;
    }
    Ok(merge)
}

impl Merge {
    fn advance(&mut self, i: usize) -> Result<()> {
        if let Next::Record(key, value) = self.readers[i].read_record()? {
            self.heap.push(Reverse((key, Reverse(i), value)));
        }
        Ok(())
    }
}

impl Iterator for Merge {
    type Item = Result<(Vec<u8>, Value)>;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(Reverse((key, Reverse(i), value))) = self.heap.pop() {
            if let Err(error) = self.advance(i) {
                return Some(Err(error));
            }
            if self.last_key.as_ref() == Some(&key) {
                continue; // Version cũ hơn.
            }
            self.last_key = Some(key.clone());
            if value.is_none() && self.drop_tombstones {
                continue;
            }
            return Some(Ok((key, value)));
        }
        None
    }
}
