use crate::data_structures::vector::Vector;

// O(n!)
// randomize the vec until its sorted
pub fn bogo_sort(vec: &mut Vector<i32>) {
    let mut sorted = false;
    while !sorted {
        for i in (1..vec.len()).rev() {
            let j = rand::random_range(0..=i);
            vec.swap(i, j);
        }

        sorted = true;
        for i in 1..vec.len() {
            if vec[i] < vec[i - 1] {
                sorted = false;
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::data_structures::vector::Vector;

    use super::bogo_sort;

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
        bogo_sort(&mut vec);
        panic!("{:?}", vec);
    }
}
