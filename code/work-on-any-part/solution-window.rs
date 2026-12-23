// This one is finished. Use it in best_days.
pub fn total(depths: &[i32]) -> i32 {
    let mut sum = 0;
    for depth in depths {
        sum += depth;
    }
    sum
}

pub fn rises(depths: &[i32]) -> usize {
    let mut count = 0;
    for day in 1..depths.len() {
        if depths[day] > depths[day - 1] {
            count += 1;
        }
    }
    count
}

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    let front = &depths[..at];
    let back = &depths[at..];
    (front, back)
}

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut sum = total(&depths[..days]);
    let mut best = sum;
    for end in days..depths.len() {
        sum += depths[end] - depths[end - days];
        if sum > best {
            best = sum;
        }
    }
    best
}

pub fn raise(part: &mut [i32], by: i32) {
    for i in 0..part.len() {
        part[i] += by;
    }
}
