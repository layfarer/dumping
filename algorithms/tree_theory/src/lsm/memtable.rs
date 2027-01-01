use std::collections::BTreeMap;

/// `None` là tombstone.
pub(super) type Value = Option<Vec<u8>>;

#[derive(Default)]
pub(super) struct MemTable {
    map: BTreeMap<Vec<u8>, Value>,
    size: usize,
}

impl MemTable {
    pub fn insert(&mut self, key: Vec<u8>, value: Value) {
        let key_len = key.len();
        let new_len = value.as_ref().map_or(0, Vec::len);
        match self.map.insert(key, value) {
            Some(old) => self.size = self.size - old.map_or(0, |v| v.len()) + new_len,
            None => self.size += key_len + new_len,
        }
    }

    pub fn get(&self, key: &[u8]) -> Option<Option<&Vec<u8>>> {
        self.map.get(key).map(Option::as_ref)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Vec<u8>, &Value)> {
        self.map.iter()
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}
