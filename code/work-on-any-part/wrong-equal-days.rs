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
        if levels[day] >= levels[day - 1] {
            count += 1;
        }
    }
    count
}

pub fn highest_total(levels: &[i32], days: usize) -> i32 {
    let mut best = total(&levels[..days]);
    for start in 0..=levels.len() - days {
        let sum = total(&levels[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}
