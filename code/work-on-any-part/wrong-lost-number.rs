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
    (&depths[..at], &depths[at + 1..])
}

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = total(&depths[..days]);
    for start in 0..=depths.len() - days {
        let sum = total(&depths[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}
