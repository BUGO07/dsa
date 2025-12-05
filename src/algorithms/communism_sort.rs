use crate::data_structures::vector::Vector;

// O(n)
// self-explainatory
pub fn communism_sort(vec: &mut Vector<i32>) {
    let mut sum = 0;
    for i in 0..vec.len() {
        sum += vec[i];
    }

    let avg = sum / vec.len() as i32;
    for i in 0..vec.len() {
        vec[i] = avg;
    }
}

#[cfg(test)]
mod tests {
    use crate::data_structures::vector::Vector;

    use super::communism_sort;

    #[test]
    #[should_panic = "[15, 15, 15, 15, 15, 15, 15, 15]"]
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
        communism_sort(&mut vec);
        panic!("{:?}", vec);
    }
}
