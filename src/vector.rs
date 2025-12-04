use std::{
    alloc::Layout,
    fmt::Debug,
    ops::{Index, IndexMut},
    ptr::NonNull,
};

const DEFAULT_CAPACITY: usize = 8;

pub struct Vector<T> {
    ptr: NonNull<T>,
    len: usize,
    capacity: usize,
}

impl<T> Vector<T> {
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            ptr: Self::alloc_cap(capacity),
            len: 0,
            capacity,
        }
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// # Safety
    /// Index must be less than len
    pub const unsafe fn get_unchecked(&self, idx: usize) -> &T {
        unsafe { self.ptr.add(idx).as_ref() }
    }

    /// # Safety
    /// Index must be less than len
    pub const unsafe fn get_unchecked_mut(&mut self, idx: usize) -> &mut T {
        unsafe { self.ptr.add(idx).as_mut() }
    }

    pub const fn get(&self, idx: usize) -> &T {
        assert!(idx < self.len, "index out of bounds");
        unsafe { self.get_unchecked(idx) }
    }

    pub const fn get_mut(&mut self, idx: usize) -> &mut T {
        assert!(idx < self.len, "index out of bounds");
        unsafe { self.get_unchecked_mut(idx) }
    }

    fn alloc_cap(capacity: usize) -> NonNull<T> {
        let layout = Layout::array::<T>(capacity).unwrap();
        let ptr = unsafe { std::alloc::alloc(layout).cast::<T>() };
        NonNull::new(ptr).unwrap_or_else(|| std::alloc::handle_alloc_error(layout))
    }

    pub fn push(&mut self, val: T) {
        self.insert(self.len, val);
    }

    pub const fn pop(&mut self) -> T {
        self.remove(self.len - 1)
    }

    pub fn resize(&mut self, size: usize) {
        if size == self.capacity {
            return;
        }

        let old_len = self.len;

        if size < old_len {
            self.len = size;
        }

        let new_ptr = Self::alloc_cap(size);

        unsafe {
            std::ptr::copy_nonoverlapping(self.ptr.as_ptr(), new_ptr.as_ptr(), self.len);

            std::alloc::dealloc(
                self.ptr.as_ptr().cast(),
                std::alloc::Layout::array::<T>(self.capacity).unwrap(),
            );
        }

        self.ptr = new_ptr;
        self.capacity = size;
    }

    pub fn insert(&mut self, idx: usize, val: T) {
        assert!(idx <= self.len, "index out of bounds");

        if self.len == self.capacity {
            self.resize((self.len * 2).max(1));
        }

        let ptr = self.ptr.as_ptr();

        unsafe {
            std::ptr::copy(ptr.add(idx), ptr.add(idx + 1), self.len - idx);
            ptr.add(idx).write(val);
        }

        self.len += 1;
    }

    pub const fn remove(&mut self, idx: usize) -> T {
        assert!(idx < self.len, "index out of bounds");
        assert!(!self.is_empty(), "cannot remove from empty vector");

        let ptr = self.ptr.as_ptr();

        let copy;

        unsafe {
            copy = ptr.add(idx).read();
            std::ptr::copy(ptr.add(idx + 1), ptr.add(idx), self.len - idx);
        }

        self.len -= 1;

        copy
    }

    pub const fn swap(&mut self, idx1: usize, idx2: usize) {
        assert!(idx1 < self.len && idx2 < self.len, "index out of bounds");

        if idx1 == idx2 {
            return;
        }

        unsafe { std::ptr::swap(self.get_mut(idx1), self.get_mut(idx2)) };
    }
}

impl<T: Debug> Debug for Vector<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[")?;
        let len = self.len();
        for i in 0..len {
            self.get(i).fmt(f)?;
            if i != len - 1 {
                f.write_str(", ")?;
            }
        }
        f.write_str("]")?;
        Ok(())
    }
}

impl<T> Default for Vector<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Index<usize> for Vector<T> {
    type Output = T;
    fn index(&self, idx: usize) -> &Self::Output {
        self.get(idx)
    }
}

impl<T> IndexMut<usize> for Vector<T> {
    fn index_mut(&mut self, idx: usize) -> &mut Self::Output {
        self.get_mut(idx)
    }
}

#[cfg(test)]
mod tests {
    use super::Vector;

    #[test]
    fn new() {
        let vec: Vector<i32> = Vector::new();
        assert_eq!(vec.len(), 0);
        assert!(vec.is_empty());
    }

    #[test]
    fn push() {
        let mut vec = Vector::new();
        vec.push(1);
        vec.push(2);
        vec.push(3);
        assert_eq!(vec.len(), 3);
        assert_eq!(vec[0], 1);
        assert_eq!(vec[1], 2);
        assert_eq!(vec[2], 3);
    }

    #[test]
    fn pop() {
        let mut vec = Vector::new();
        vec.push(10);
        vec.push(20);
        assert_eq!(vec.pop(), 20);
        assert_eq!(vec.pop(), 10);
        assert_eq!(vec.len(), 0);
    }

    #[test]
    fn insert() {
        let mut vec = Vector::new();
        vec.push(1);
        vec.push(3);
        vec.insert(1, 2);
        assert_eq!(vec.len(), 3);
        assert_eq!(vec[0], 1);
        assert_eq!(vec[1], 2);
        assert_eq!(vec[2], 3);
    }

    #[test]
    fn remove() {
        let mut vec = Vector::new();
        vec.push(1);
        vec.push(2);
        vec.push(3);
        assert_eq!(vec.remove(1), 2);
        assert_eq!(vec.len(), 2);
        assert_eq!(vec[0], 1);
        assert_eq!(vec[1], 3);
    }

    #[test]
    fn resize() {
        let mut vec = Vector::new();
        vec.push(1);
        vec.push(2);
        vec.push(3);
        vec.resize(2);
        assert_eq!(vec.len(), 2);
        assert_eq!(vec[0], 1);
        assert_eq!(vec[1], 2);
    }

    #[test]
    fn index() {
        let mut vec = Vector::new();
        vec.push(5);
        vec[0] = 10;
        assert_eq!(vec[0], 10);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn get_out_of_bounds() {
        let vec: Vector<i32> = Vector::new();
        let _ = vec[0];
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn remove_out_of_bounds() {
        let mut vec: Vector<i32> = Vector::new();
        vec.remove(0);
    }

    #[test]
    fn reallocation() {
        let mut vec = Vector::with_capacity(2);
        vec.push(1);
        vec.push(2);
        vec.push(3);
        assert_eq!(vec.len(), 3);
        assert_eq!(vec[2], 3);
    }

    #[test]
    fn test_default_trait() {
        let vec: Vector<i32> = Vector::default();
        assert_eq!(vec.len(), 0);
    }

    #[test]
    fn swap() {
        let mut vec = Vector::new();
        vec.push(1);
        vec.push(2);
        vec.push(3);
        vec.swap(0, 1);
        assert_eq!(vec[1], 1);
        assert_eq!(vec[0], 2);
        assert_eq!(vec[2], 3);
    }
}
