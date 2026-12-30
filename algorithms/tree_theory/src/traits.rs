//! Trait dùng chung giữa các loại cây.

use std::ops::Range;

/// Map có key được sắp thứ tự.
pub trait TreeMap<K: Ord, V> {
    /// Thêm cặp key và value. Trả về value cũ nếu key đã tồn tại.
    fn insert(&mut self, key: K, value: V) -> Option<V>;
    /// Tìm value theo key.
    fn get(&self, key: &K) -> Option<&V>;
    /// Xóa key và trả về value của key đó.
    fn remove(&mut self, key: &K) -> Option<V>;
    /// Số key đang lưu.
    fn len(&self) -> usize;

    /// Kiểm tra map rỗng.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Kiểm tra key tồn tại.
    fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }
}

/// Truy vấn gộp trên một đoạn nửa mở `[start, end)`.
pub trait RangeQuery {
    /// Kiểu kết quả.
    type Output;

    /// Gộp các phần tử trong đoạn. Cần `&mut self` để đẩy lazy value.
    ///
    /// # Panics
    ///
    /// Panic nếu đoạn vượt quá kích thước.
    fn query(&mut self, range: Range<usize>) -> Self::Output;
}
