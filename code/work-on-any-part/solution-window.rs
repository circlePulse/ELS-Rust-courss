// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    let mut count = 0;
    for day in 1..levels.len() {
        if levels[day] > levels[day - 1] {
            count += 1;
        }
    }
    count
}

pub fn highest_total(levels: &[i32], days: usize) -> i32 {
    let mut sum = total(&levels[..days]);
    let mut best = sum;
    for end in days..levels.len() {
        sum += levels[end] - levels[end - days];
        if sum > best {
            best = sum;
        }
    }
    best
}
