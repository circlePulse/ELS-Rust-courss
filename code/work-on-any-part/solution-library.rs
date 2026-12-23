pub fn total(depths: &[i32]) -> i32 {
    depths.iter().sum()
}

pub fn rises(depths: &[i32]) -> usize {
    depths.windows(2).filter(|pair| pair[1] > pair[0]).count()
}

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    depths.split_at(at)
}

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    depths.windows(days).map(total).max().unwrap()
}

pub fn raise(part: &mut [i32], by: i32) {
    part.iter_mut().for_each(|depth| *depth += by);
}
