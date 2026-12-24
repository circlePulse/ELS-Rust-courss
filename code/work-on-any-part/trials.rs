// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: earlier solution: library
pub fn total(levels: &[i32]) -> i32 {
    levels.iter().sum()
}

pub fn rises(levels: &[i32]) -> usize {
    levels.windows(2).filter(|pair| pair[1] > pair[0]).count()
}

pub fn highest_total(levels: &[i32], days: usize) -> i32 {
    levels.windows(days).map(total).max().unwrap()
}

// === accept: earlier solution: window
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

// === accept: keeps the level of the day before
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
    let mut before = 1000;
    for level in levels {
        if *level > before {
            count += 1;
        }
        before = *level;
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

// === accept: asks for short lists first
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    if levels.len() < 2 {
        return 0;
    }
    let mut count = 0;
    for i in 0..levels.len() - 1 {
        if levels[i + 1] > levels[i] {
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

// === accept: walks with a while loop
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
    let mut i = 1;
    while i < levels.len() {
        count += if levels[i - 1] < levels[i] { 1 } else { 0 };
        i += 1;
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

// === accept: skips the first number with a slice
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    if levels.is_empty() {
        return 0;
    }
    let mut before = levels[0];
    let mut count = 0;
    for &level in &levels[1..] {
        if level > before {
            count += 1;
        }
        before = level;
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

// === accept: calls itself for the rest
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    if levels.len() < 2 {
        0
    } else if levels[1] > levels[0] {
        1 + rises(&levels[1..])
    } else {
        rises(&levels[1..])
    }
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

// === accept: names both parts and returns them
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
    let mut best = total(&levels[..days]);
    for start in 0..=levels.len() - days {
        let sum = total(&levels[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}

// === accept: collects all totals first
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
    let mut totals = Vec::new();
    for start in 0..=(levels.len() - days) {
        totals.push(total(&levels[start..(start + days)]));
    }
    let mut best = totals[0];
    for sum in totals {
        if sum > best { best = sum; }
    }
    best
}

// === accept: adds up by hand in an inner loop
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
    let mut best = i32::MIN;
    for start in 0..levels.len() + 1 - days {
        let mut sum = 0;
        for i in 0..days {
            sum += levels[start + i];
        }
        if sum > best {
            best = sum;
        }
    }
    best
}

// === accept: counts the end instead of the start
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
    let mut best = -1_000_000;
    for end in days..=levels.len() {
        let sum = total(&levels[end - days..end]);
        best = best.max(sum);
    }
    best
}

// === accept: uses a while loop with a flag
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
    let mut best = 0;
    let mut first = true;
    let mut start = 0;
    while start + days <= levels.len() {
        let sum = total(&levels[start..start + days]);
        if first || sum > best {
            best = sum;
            first = false;
        }
        start += 1;
    }
    best
}

// === accept: rises: positions from 1
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; for i in 1..levels.len() { if levels[i] > levels[i - 1] { n += 1; } } n }

// === accept: rises: windows
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

// === accept: rises: remembers the last one
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; let mut last = 1000; for d in levels { if *d > last { n += 1; } last = *d; } n }

// === accept: rises: slices beside each other
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { if levels.len() < 2 { return 0; } let (a, b) = (&levels[..levels.len() - 1], &levels[1..]); let mut n = 0; for i in 0..a.len() { if a[i] < b[i] { n += 1; } } n }

// === accept: rises: recursion
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { if levels.len() < 2 { 0 } else { (levels[1] > levels[0]) as usize + rises(&levels[1..]) } }

// === accept: highest_total: total of each part
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut best = total(&list[..days]); for start in 1..=list.len() - days { let t = total(&list[start..start + days]); if t > best { best = t; } } best }

// === accept: highest_total: windows
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

// === accept: highest_total: slides along
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut now = total(&list[..days]); let mut best = now; for i in days..list.len() { now += list[i] - list[i - days]; best = best.max(now); } best }

// === accept: highest_total: starts very low
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut best = -1_000_001; let mut start = 0; while start + days <= list.len() { let t = total(&list[start..start + days]); if t > best { best = t; } start += 1; } best }

// === accept: highest_total: i32::MIN and two loops
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut best = i32::MIN; for i in 0..list.len() { if i + days > list.len() { break; } let mut s = 0; for k in 0..days { s += list[i + k]; } if s > best { best = s } } best }

// === accept: highest_total: the list gets shorter
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut rest = list; let mut best = total(&rest[..days]); while rest.len() > days { rest = &rest[1..]; let t = total(&rest[..days]); if t > best { best = t; } } best }

// === accept: rises: zip
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(levels: &[i32]) -> usize { levels.iter().zip(levels.iter().skip(1)).filter(|(a, b)| b > a).count() }

// === accept: rises: enumerate
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; for (i, d) in levels.iter().enumerate() { if i > 0 && *d > levels[i - 1] { n += 1; } } n }

// === accept: rises: cut one after the other
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(levels: &[i32]) -> usize { let mut rest = levels; let mut n = 0; while rest.len() > 1 { if rest[0] < rest[1] { n += 1; } rest = &rest[1..]; } n }

// === accept: highest_total: sums from the start
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(d: &[i32], days: usize) -> i32 { let mut s = vec![0]; for n in d { s.push(s[s.len() - 1] + n); } let mut best = s[days]; for i in days..s.len() { if s[i] - s[i - days] > best { best = s[i] - s[i - days]; } } best }

// === accept: highest_total: a list of all totals
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(d: &[i32], days: usize) -> i32 { let mut all = Vec::new(); for i in 0..d.len() + 1 - days { all.push(total(&d[i..i + days])); } let mut best = all[0]; for t in all { if t > best { best = t; } } best }

// === accept: highest_total: recursion
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(d: &[i32], days: usize) -> i32 { let first = total(&d[..days]); if d.len() == days { first } else { first.max(highest_total(&d[1..], days)) } }

// === reject: counts the falls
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
        if levels[day] < levels[day - 1] {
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

// === reject: gives back the number of days without a rise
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
    levels.len() - count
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

// === reject: leaves out the last day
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
    for day in 1..levels.len().max(2) - 1 {
        if levels[day] > levels[day - 1] {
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

// === reject: begins at the third day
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
    for day in 2..levels.len() {
        if levels[day] > levels[day - 1] {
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

// === reject: counts in one byte
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    let mut count: u8 = 0;
    for day in 1..levels.len() {
        if levels[day] > levels[day - 1] {
            count = count.wrapping_add(1);
        }
    }
    count as usize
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

// === reject: compares with the first day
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
        if levels[day] > levels[0] {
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

// === reject: panics for an empty list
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
    for i in 0..levels.len() - 1 {
        if levels[i + 1] > levels[i] {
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

// === reject: finds the smallest total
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
    let mut best = total(&levels[..days]);
    for start in 0..=levels.len() - days {
        let sum = total(&levels[start..start + days]);
        if sum < best {
            best = sum;
        }
    }
    best
}

// === reject: finds the position of the best part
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
    let mut best = total(&levels[..days]);
    let mut place = 0;
    for start in 0..=levels.len() - days {
        let sum = total(&levels[start..start + days]);
        if sum > best {
            best = sum;
            place = start as i32;
        }
    }
    place
}

// === reject: takes the first days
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
    total(&levels[..days])
}

// === reject: takes one day too many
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
    let mut best = total(&levels[..days]);
    for start in 0..levels.len() - days {
        let sum = total(&levels[start..=start + days]);
        if sum > best { best = sum; }
    }
    best
}

// === reject: adds the largest numbers, wherever they are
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
    let mut sorted = levels.to_vec();
    sorted.sort();
    total(&sorted[levels.len() - days..])
}

// === reject: jumps from part to part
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
    let mut best = total(&levels[..days]);
    let mut start = 0;
    while start + days <= levels.len() {
        best = best.max(total(&levels[start..start + days]));
        start += days;
    }
    best
}

// === reject: begins with -1000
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
    let mut best = -1000;
    for start in 0..=levels.len() - days {
        let sum = total(&levels[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}

// === reject: rises: also when equal
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; for i in 1..levels.len() { if levels[i] >= levels[i - 1] { n += 1; } } n }

// === reject: rises: falls
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; for i in 1..levels.len() { if levels[i] < levels[i - 1] { n += 1; } } n }

// === reject: rises: begins with 0 as the day before
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; let mut last = 0; for d in levels { if *d > last { n += 1; } last = *d; } n }

// === reject: rises: panics for an empty list
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; for i in 0..levels.len() - 1 { if levels[i + 1] > levels[i] { n += 1; } } n }

// === reject: rises: leaves out the last day
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; for i in 1..levels.len() { if i + 1 < levels.len() && levels[i] > levels[i - 1] { n += 1; } } n }

// === reject: rises: leaves out the second day
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; for i in 2..levels.len() { if levels[i] > levels[i - 1] { n += 1; } } n }

// === reject: rises: higher than all before
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; let mut top = 1001; for d in levels { if top == 1001 { top = *d; } else if *d > top { n += 1; top = *d; } } n }

// === reject: rises: groups of rising days
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; let mut up = false; for i in 1..levels.len() { let now = levels[i] > levels[i - 1]; if now && !up { n += 1; } up = now; } n }

// === reject: rises: at most 255
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0u8; for i in 1..levels.len() { if levels[i] > levels[i - 1] { n = n.wrapping_add(1); } } n as usize }

// === reject: rises: at most 999 numbers
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(levels: &[i32], days: usize) -> i32 { let mut best = total(&levels[..days]); for i in 0..=levels.len() - days { let t = total(&levels[i..i + days]); if t > best { best = t; } } best }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; for i in 1..levels.len().min(999) { if levels[i] > levels[i - 1] { n += 1; } } n }

// === reject: highest_total: starts at 0
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut best = 0; for i in 0..=list.len() - days { let t = total(&list[i..i + days]); if t > best { best = t; } } best }

// === reject: highest_total: starts at -1000
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut best = -1000; for i in 0..=list.len() - days { let t = total(&list[i..i + days]); if t > best { best = t; } } best }

// === reject: highest_total: starts at -100 000
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut best = -100_000; for i in 0..=list.len() - days { let t = total(&list[i..i + days]); if t > best { best = t; } } best }

// === reject: highest_total: leaves out the last days
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut best = total(&list[..days]); for i in 0..list.len() - days { let t = total(&list[i..i + days]); if t > best { best = t; } } best }

// === reject: highest_total: leaves out the first days
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { if list.len() == days { return total(list); } let mut best = i32::MIN; for i in 1..=list.len() - days { let t = total(&list[i..i + days]); if t > best { best = t; } } best }

// === reject: highest_total: the largest numbers, not in a row
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut v = list.to_vec(); v.sort(); total(&v[v.len() - days..]) }

// === reject: highest_total: steps by whole groups
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { list.chunks_exact(days).map(total).max().unwrap() }

// === reject: highest_total: the best run up to that many days
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { (1..=days).flat_map(|n| list.windows(n).map(total)).max().unwrap() }

// === reject: highest_total: the start instead of the total
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut best = 0; for i in 0..=list.len() - days { if total(&list[i..i + days]) > total(&list[best..best + days]) { best = i; } } best as i32 }

// === reject: highest_total: one day too few
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let mut best = i32::MIN; for i in 0..=list.len() - days { let t = total(&list[i..i + days - 1]); if t > best { best = t; } } best }

// === reject: highest_total: through i16
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { list.windows(days).map(|w| w.iter().fold(0i16, |s, x| s.wrapping_add(*x as i16)) as i32).max().unwrap() }

// === reject: highest_total: at most 500 days
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(list: &[i32], days: usize) -> i32 { let d = days.min(500); list.windows(d).map(total).max().unwrap() }

// === reject: rises: pairs that do not overlap
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(levels: &[i32]) -> usize { levels.chunks_exact(2).filter(|w| w[1] > w[0]).count() }

// === reject: rises: the sum of the rises
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(levels: &[i32]) -> usize { let mut n = 0; for i in 1..levels.len() { if levels[i] > levels[i - 1] { n += (levels[i] - levels[i - 1]) as usize; } } n }

// === reject: rises: higher than the first
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(levels: &[i32]) -> usize { levels.iter().filter(|d| **d > levels[0]).count() }

// === reject: rises: the first day counts
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn highest_total(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(levels: &[i32]) -> usize { if levels.is_empty() { return 0; } 1 + levels.windows(2).filter(|w| w[1] > w[0]).count() }

// === reject: highest_total: the last total
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(d: &[i32], days: usize) -> i32 { let mut best = 0; for i in 0..=d.len() - days { best = total(&d[i..i + days]); } best }

// === reject: highest_total: the smallest
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(d: &[i32], days: usize) -> i32 { d.windows(days).map(total).min().unwrap() }

// === reject: highest_total: the best days however many
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(d: &[i32], _days: usize) -> i32 { let mut best = d[0]; for i in 0..d.len() { for k in i + 1..=d.len().min(i + 50) { best = best.max(total(&d[i..k])); } } best }

// === reject: highest_total: goes round the end
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(d: &[i32], days: usize) -> i32 { let mut best = i32::MIN; for i in 0..d.len() { let mut s = 0; for k in 0..days { s += d[(i + k) % d.len()]; } best = best.max(s); } best }

// === reject: highest_total: a part that is too short at the end
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(d: &[i32], days: usize) -> i32 { let mut best = i32::MIN; for i in 0..d.len() { best = best.max(total(&d[i..(i + days).min(d.len())])); } best }

// === reject: highest_total: all without a sign
pub fn total(levels: &[i32]) -> i32 { let mut sum = 0; for level in levels { sum += level; } sum }

pub fn rises(levels: &[i32]) -> usize { levels.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn highest_total(d: &[i32], days: usize) -> i32 { d.windows(days).map(|w| w.iter().map(|n| n.abs()).sum()).max().unwrap() }
