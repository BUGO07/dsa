use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use crate::data_structures::vector::Vector;

unsafe impl Send for Vector<u64> {} // uhmm dont mind this

// O(n)
// each number spawns a thread that sleeps for its value, then inserts itself to a new vec
pub fn sleep_sort(vec: &Vector<u64>) -> Vector<u64> {
    let sorted = Arc::new(Mutex::new(Vector::new()));
    let mut handles = vec![];

    for i in 0..vec.len() {
        let cloned = sorted.clone();
        let x = vec[i];
        handles.push(std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(x));
            cloned.lock().unwrap().push(x);
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    Arc::try_unwrap(sorted).unwrap().into_inner().unwrap()
}

#[cfg(test)]
mod tests {
    use crate::data_structures::vector::Vector;

    use super::sleep_sort;

    #[test]
    #[should_panic = "[1, 2, 4, 5, 7, 8, 31, 66]"]
    fn sort() {
        let mut vec = Vector::new();
        vec.push(7);
        vec.push(4);
        vec.push(2);
        vec.push(1);
        vec.push(5);
        vec.push(8);
        vec.push(31);
        vec.push(66);
        panic!("{:?}", sleep_sort(&vec));
    }
}
