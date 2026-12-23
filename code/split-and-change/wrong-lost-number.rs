pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at + 1..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}
