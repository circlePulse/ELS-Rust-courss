pub fn cut(levels: &[i32], at: usize) -> (Vec<i32>, Vec<i32>) {
    (levels[..at].to_vec(), levels[at..].to_vec())
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}
