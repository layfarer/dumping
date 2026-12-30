pub(super) struct Node<K, V> {
    pub keys: Vec<K>,
    pub values: Vec<V>,
    /// Index trong arena. Rỗng nếu node là leaf.
    pub children: Vec<usize>,
}

impl<K, V> Node<K, V> {
    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

impl<K, V> Default for Node<K, V> {
    fn default() -> Self {
        Self {
            keys: Vec::new(),
            values: Vec::new(),
            children: Vec::new(),
        }
    }
}
