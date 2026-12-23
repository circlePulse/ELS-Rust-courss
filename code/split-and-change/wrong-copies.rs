pub fn cut(depths: &[i32], at: usize) -> (Vec<i32>, Vec<i32>) {
    (depths[..at].to_vec(), depths[at..].to_vec())
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}
