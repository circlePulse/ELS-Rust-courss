pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at + 1..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}
