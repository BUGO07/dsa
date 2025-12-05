use std::fmt::Debug;

use crate::data_structures::vector::Vector;

// min heap
pub struct BinaryHeap<T: PartialOrd> {
    tree: Vector<T>,
    max: bool,
}

impl<T: PartialOrd> Default for BinaryHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: PartialOrd> BinaryHeap<T> {
    pub fn new() -> Self {
        Self {
            tree: Vector::new(),
            max: false, // min heap by default
        }
    }

    pub fn new_max() -> Self {
        Self {
            tree: Vector::new(),
            max: true,
        }
    }

    pub const fn len(&self) -> usize {
        self.tree.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub const fn into_inner(self) -> Vector<T> {
        self.tree
    }

    pub const fn inner(&self) -> &Vector<T> {
        &self.tree
    }

    pub const fn inner_mut(&mut self) -> &mut Vector<T> {
        &mut self.tree
    }

    pub const fn parent(&self, idx: usize) -> usize {
        (idx.saturating_sub(1)) / 2
    }

    pub const fn left_child(&self, idx: usize) -> usize {
        2 * idx + 1
    }

    pub const fn right_child(&self, idx: usize) -> usize {
        2 * idx + 2
    }

    pub fn insert(&mut self, data: T) {
        self.tree.push(data);
        self.heapify();
    }

    pub fn dfs(&self, data: &T) -> Option<usize> {
        self.dfs_from(0, data)
    }

    pub fn dfs_from(&self, i: usize, data: &T) -> Option<usize> {
        if i >= self.len() {
            return None;
        }

        if self.tree.get(i) == data {
            return Some(i);
        }

        if let Some(idx) = self.dfs_from(self.left_child(i), data) {
            return Some(idx);
        }

        self.dfs_from(self.right_child(i), data)
    }

    pub fn heapify(&mut self) {
        let mut idx = self.len() - 1;
        let mut parent = if idx != 0 { self.parent(idx) } else { return };
        loop {
            let current = self.tree.get(idx);
            let p = self.tree.get(parent);
            if if self.max { current > p } else { current < p } {
                self.tree.swap(idx, parent);
                idx = parent;
                if idx == 0 {
                    break;
                }
                parent = self.parent(idx);
            } else {
                break;
            }
        }
    }

    pub fn min(&self) -> &T {
        if self.max {
            self.get_farthest()
        } else {
            self.tree.get(0)
        }
    }

    pub fn max(&self) -> &T {
        if self.max {
            self.tree.get(0)
        } else {
            self.get_farthest()
        }
    }

    fn get_farthest(&self) -> &T {
        let len = self.len();
        let mut max = self.tree.get(len - 1);
        for i in (len / 2)..(len - 1) {
            let x = self.tree.get(i);
            if if self.max { x < max } else { x > max } {
                max = x;
            }
        }

        max
    }
}

impl<T: PartialOrd + Debug> Debug for BinaryHeap<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.tree.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::BinaryHeap;

    #[test]
    fn new() {
        let heap: BinaryHeap<i32> = BinaryHeap::new();
        assert_eq!(heap.len(), 0);
        assert!(heap.is_empty());
    }

    fn make_min_heap() -> BinaryHeap<i32> {
        let mut heap = BinaryHeap::new();
        heap.insert(5);
        heap.insert(8);
        heap.insert(2);
        heap.insert(9);
        heap.insert(7);
        heap.insert(1);
        heap
    }

    fn make_max_heap() -> BinaryHeap<i32> {
        let mut heap = BinaryHeap::new_max();
        heap.insert(5);
        heap.insert(8);
        heap.insert(2);
        heap.insert(9);
        heap.insert(7);
        heap.insert(1);
        heap
    }

    #[test]
    #[should_panic = "[1, 7, 2, 9, 8, 5]"]
    fn insert() {
        panic!("{:?}", make_min_heap());
    }

    #[test]
    #[should_panic = "[9, 8, 2, 5, 7, 1]"]
    fn insert_max() {
        panic!("{:?}", make_max_heap());
    }

    #[test]
    fn min() {
        assert_eq!(make_min_heap().min(), &1);
    }

    #[test]
    fn max() {
        assert_eq!(make_min_heap().max(), &9);
    }

    #[test]
    fn min_max() {
        assert_eq!(make_max_heap().min(), &1);
    }

    #[test]
    fn max_max() {
        assert_eq!(make_max_heap().max(), &9);
    }

    #[test]
    fn parent() {
        let heap = make_min_heap();
        assert_eq!(heap.inner().get(heap.parent(4)), &7);
    }

    #[test]
    fn children() {
        let heap = make_min_heap();

        // 1 -> 7 | 2
        assert_eq!(heap.inner().get(heap.left_child(0)), &7);
        assert_eq!(heap.inner().get(heap.right_child(0)), &2);
        // 7 -> 9 | 8
        assert_eq!(heap.inner().get(heap.left_child(1)), &9);
        assert_eq!(heap.inner().get(heap.right_child(1)), &8);
        // 2 -> 5 | -
        assert_eq!(heap.inner().get(heap.left_child(2)), &5);
    }

    #[test]
    fn parent_max() {
        let heap = make_max_heap();
        assert_eq!(heap.inner().get(heap.parent(4)), &8);
    }

    #[test]
    fn children_max() {
        let heap = make_max_heap();

        // 9 -> 8 | 2
        assert_eq!(heap.inner().get(heap.left_child(0)), &8);
        assert_eq!(heap.inner().get(heap.right_child(0)), &2);
        // 8 -> 5 | 7
        assert_eq!(heap.inner().get(heap.left_child(1)), &5);
        assert_eq!(heap.inner().get(heap.right_child(1)), &7);
        // 2 -> 1 | -
        assert_eq!(heap.inner().get(heap.left_child(2)), &1);
    }

    #[test]
    fn dfs_min() {
        let heap = make_min_heap();

        assert_eq!(heap.dfs(&2), Some(2));
        assert_eq!(heap.dfs(&9), Some(3));
    }

    #[test]
    fn dfs_max() {
        let heap = make_max_heap();

        assert_eq!(heap.dfs(&2), Some(2));
        assert_eq!(heap.dfs(&5), Some(3));
    }
}
