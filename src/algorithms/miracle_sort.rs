use crate::data_structures::vector::Vector;

// O(infinity)
// relies on a miracle to sort an array
pub fn miracle_sort(vec: &mut Vector<i32>) {
    let mut cycles = 0;
    let mut sorted = false;
    while !sorted {
        sorted = true;
        for i in 1..vec.len() {
            if vec[i] < vec[i - 1] {
                sorted = false;
                break;
            }
        }
        // avoid infinite loop
        cycles += 1;
        if cycles > 10000000 {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::data_structures::vector::Vector;

    use super::miracle_sort;

    #[test]
    #[should_panic = "[7, 4, 2, 1, 5, 8, 31, 66]"]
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
        miracle_sort(&mut vec);
        panic!("{:?}", vec);
    }
}
