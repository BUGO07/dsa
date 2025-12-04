use std::{
    fmt::Debug,
    ops::{Index, IndexMut},
    ptr::NonNull,
};

pub struct LinkNode<T> {
    next: Option<NonNull<LinkNode<T>>>,
    data: T,
}

pub struct LinkedList<T> {
    first: Option<NonNull<LinkNode<T>>>,
    len: usize,
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        Self {
            first: None,
            len: 0,
        }
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn push_front(&mut self, data: T) {
        let node: LinkNode<T>;
        if let Some(first) = self.first {
            node = LinkNode {
                data,
                next: Some(first),
            };
        } else {
            node = LinkNode { data, next: None };
        }
        self.first = Some(NonNull::from(Box::leak(Box::new(node))));

        self.len += 1;
    }

    pub fn push_back(&mut self, data: T) {
        if self.is_empty() {
            self.first = Some(NonNull::from(Box::leak(Box::new(LinkNode {
                data,
                next: None,
            }))));
        } else {
            let node = self.get_mut(self.len() - 1).unwrap();
            node.next = Some(NonNull::from(Box::leak(Box::new(LinkNode {
                data,
                next: None,
            }))))
        }

        self.len += 1;
    }

    pub fn pop_front(&mut self) {
        assert!(!self.is_empty(), "list is empty");
        let first = unsafe { self.first.unwrap().as_ref() };
        if let Some(next) = first.next {
            self.first = Some(next);
        } else {
            self.first = None;
        }

        self.len -= 1;
    }

    pub fn pop_back(&mut self) {
        assert!(!self.is_empty(), "list is empty");
        if self.len == 1 {
            self.first = None;
        } else {
            self.get_mut(self.len() - 2).unwrap().next = None;
        }

        self.len -= 1;
    }

    pub const fn get(&self, idx: usize) -> Option<&LinkNode<T>> {
        let mut i = 0;
        let mut next = self.first;
        while let Some(node_ptr) = next {
            let node = unsafe { node_ptr.as_ref() };
            if i == idx {
                return Some(node);
            }
            next = node.next;
            i += 1;
        }

        None
    }

    pub const fn get_mut(&mut self, idx: usize) -> Option<&mut LinkNode<T>> {
        let mut i = 0;
        let mut next = self.first;
        while let Some(mut node_ptr) = next {
            let node = unsafe { node_ptr.as_mut() };
            if i == idx {
                return Some(node);
            }
            next = node.next;
            i += 1;
        }

        None
    }
}

impl<T> Index<usize> for LinkedList<T> {
    type Output = T;
    fn index(&self, idx: usize) -> &Self::Output {
        &self.get(idx).unwrap().data
    }
}

impl<T> IndexMut<usize> for LinkedList<T> {
    fn index_mut(&mut self, idx: usize) -> &mut Self::Output {
        &mut self.get_mut(idx).unwrap().data
    }
}

impl<T: Debug> Debug for LinkedList<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[")?;
        let len = self.len();
        for i in 0..len {
            self.get(i).unwrap().data.fmt(f)?;
            if i != len - 1 {
                f.write_str(", ")?;
            }
        }
        f.write_str("]")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::LinkedList;

    #[test]
    fn new() {
        let list: LinkedList<i32> = LinkedList::new();
        assert_eq!(list.len(), 0);
        assert!(list.is_empty());
    }

    #[test]
    fn push_back() {
        let mut list = LinkedList::new();
        list.push_back(1);
        list.push_back(2);
        list.push_back(3);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0], 1);
        assert_eq!(list[1], 2);
        assert_eq!(list[2], 3);
    }

    #[test]
    fn push_front() {
        let mut list = LinkedList::new();
        list.push_front(1);
        list.push_front(2);
        list.push_front(3);
        assert_eq!(list.len(), 3);
        assert_eq!(list[2], 1);
        assert_eq!(list[1], 2);
        assert_eq!(list[0], 3);
    }

    #[test]
    fn pop_back() {
        let mut list = LinkedList::new();
        list.push_back(1);
        list.push_back(2);
        list.push_back(3);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0], 1);
        assert_eq!(list[1], 2);
        list.pop_back();
        assert!(list.get(2).is_none());
    }

    #[test]
    fn pop_front() {
        let mut list = LinkedList::new();
        list.push_front(1);
        list.push_front(2);
        list.push_front(3);
        assert_eq!(list.len(), 3);
        list.pop_front();
        assert!(list.get(2).is_none());
        assert_eq!(list[1], 1);
        assert_eq!(list[0], 2);
    }
}
