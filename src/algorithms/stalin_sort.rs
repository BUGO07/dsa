use crate::data_structures::vector::Vector;

// O(n)
// removes anything thats out of ORDER
pub fn stalin_sort<T: PartialOrd>(vec: &mut Vector<T>) {
    let mut purged = 0;
    for i in 1..vec.len() {
        if vec[i - 1 - purged] > vec[i - purged] {
            vec.remove(i - purged);
            purged += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::data_structures::vector::Vector;

    use super::stalin_sort;

    #[test]
    #[should_panic = "[7, 8, 31, 66]"]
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
        stalin_sort(&mut vec);
        panic!("{:?}", vec);
    }
}
