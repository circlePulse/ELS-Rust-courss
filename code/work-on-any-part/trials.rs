// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: earlier solution: library
pub fn total(depths: &[i32]) -> i32 {
    depths.iter().sum()
}

pub fn rises(depths: &[i32]) -> usize {
    depths.windows(2).filter(|pair| pair[1] > pair[0]).count()
}

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    depths.windows(days).map(total).max().unwrap()
}

// === accept: earlier solution: window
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

// === accept: keeps the level of the day before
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
    let mut before = 1000;
    for depth in depths {
        if *depth > before {
            count += 1;
        }
        before = *depth;
    }
    count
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

// === accept: asks for short lists first
// This one is finished. Use it in best_days.
pub fn total(depths: &[i32]) -> i32 {
    let mut sum = 0;
    for depth in depths {
        sum += depth;
    }
    sum
}

pub fn rises(depths: &[i32]) -> usize {
    if depths.len() < 2 {
        return 0;
    }
    let mut count = 0;
    for i in 0..depths.len() - 1 {
        if depths[i + 1] > depths[i] {
            count += 1;
        }
    }
    count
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

// === accept: walks with a while loop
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
    let mut i = 1;
    while i < depths.len() {
        count += if depths[i - 1] < depths[i] { 1 } else { 0 };
        i += 1;
    }
    count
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

// === accept: skips the first number with a slice
// This one is finished. Use it in best_days.
pub fn total(depths: &[i32]) -> i32 {
    let mut sum = 0;
    for depth in depths {
        sum += depth;
    }
    sum
}

pub fn rises(depths: &[i32]) -> usize {
    if depths.is_empty() {
        return 0;
    }
    let mut before = depths[0];
    let mut count = 0;
    for &depth in &depths[1..] {
        if depth > before {
            count += 1;
        }
        before = depth;
    }
    count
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

// === accept: calls itself for the rest
// This one is finished. Use it in best_days.
pub fn total(depths: &[i32]) -> i32 {
    let mut sum = 0;
    for depth in depths {
        sum += depth;
    }
    sum
}

pub fn rises(depths: &[i32]) -> usize {
    if depths.len() < 2 {
        0
    } else if depths[1] > depths[0] {
        1 + rises(&depths[1..])
    } else {
        rises(&depths[1..])
    }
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

// === accept: names both parts and returns them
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

// === accept: collects all totals first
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut totals = Vec::new();
    for start in 0..=(depths.len() - days) {
        totals.push(total(&depths[start..(start + days)]));
    }
    let mut best = totals[0];
    for sum in totals {
        if sum > best { best = sum; }
    }
    best
}

// === accept: adds up by hand in an inner loop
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = i32::MIN;
    for start in 0..depths.len() + 1 - days {
        let mut sum = 0;
        for i in 0..days {
            sum += depths[start + i];
        }
        if sum > best {
            best = sum;
        }
    }
    best
}

// === accept: counts the end instead of the start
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = -1_000_000;
    for end in days..=depths.len() {
        let sum = total(&depths[end - days..end]);
        best = best.max(sum);
    }
    best
}

// === accept: uses a while loop with a flag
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = 0;
    let mut first = true;
    let mut start = 0;
    while start + days <= depths.len() {
        let sum = total(&depths[start..start + days]);
        if first || sum > best {
            best = sum;
            first = false;
        }
        start += 1;
    }
    best
}

// === accept: rises: positions from 1
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; for i in 1..depths.len() { if depths[i] > depths[i - 1] { n += 1; } } n }

// === accept: rises: windows
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

// === accept: rises: remembers the last one
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; let mut last = 1000; for d in depths { if *d > last { n += 1; } last = *d; } n }

// === accept: rises: slices beside each other
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { if depths.len() < 2 { return 0; } let (a, b) = (&depths[..depths.len() - 1], &depths[1..]); let mut n = 0; for i in 0..a.len() { if a[i] < b[i] { n += 1; } } n }

// === accept: rises: recursion
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { if depths.len() < 2 { 0 } else { (depths[1] > depths[0]) as usize + rises(&depths[1..]) } }

// === accept: best_days: total of each part
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut best = total(&list[..days]); for start in 1..=list.len() - days { let t = total(&list[start..start + days]); if t > best { best = t; } } best }

// === accept: best_days: windows
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

// === accept: best_days: slides along
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut now = total(&list[..days]); let mut best = now; for i in days..list.len() { now += list[i] - list[i - days]; best = best.max(now); } best }

// === accept: best_days: starts very low
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut best = -1_000_001; let mut start = 0; while start + days <= list.len() { let t = total(&list[start..start + days]); if t > best { best = t; } start += 1; } best }

// === accept: best_days: i32::MIN and two loops
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut best = i32::MIN; for i in 0..list.len() { if i + days > list.len() { break; } let mut s = 0; for k in 0..days { s += list[i + k]; } if s > best { best = s } } best }

// === accept: best_days: the list gets shorter
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut rest = list; let mut best = total(&rest[..days]); while rest.len() > days { rest = &rest[1..]; let t = total(&rest[..days]); if t > best { best = t; } } best }

// === accept: rises: zip
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(depths: &[i32]) -> usize { depths.iter().zip(depths.iter().skip(1)).filter(|(a, b)| b > a).count() }

// === accept: rises: enumerate
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; for (i, d) in depths.iter().enumerate() { if i > 0 && *d > depths[i - 1] { n += 1; } } n }

// === accept: rises: cut one after the other
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(depths: &[i32]) -> usize { let mut rest = depths; let mut n = 0; while rest.len() > 1 { if rest[0] < rest[1] { n += 1; } rest = &rest[1..]; } n }

// === accept: best_days: sums from the start
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(d: &[i32], days: usize) -> i32 { let mut s = vec![0]; for n in d { s.push(s[s.len() - 1] + n); } let mut best = s[days]; for i in days..s.len() { if s[i] - s[i - days] > best { best = s[i] - s[i - days]; } } best }

// === accept: best_days: a list of all totals
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(d: &[i32], days: usize) -> i32 { let mut all = Vec::new(); for i in 0..d.len() + 1 - days { all.push(total(&d[i..i + days])); } let mut best = all[0]; for t in all { if t > best { best = t; } } best }

// === accept: best_days: recursion
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(d: &[i32], days: usize) -> i32 { let first = total(&d[..days]); if d.len() == days { first } else { first.max(best_days(&d[1..], days)) } }

// === reject: counts the falls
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
        if depths[day] < depths[day - 1] {
            count += 1;
        }
    }
    count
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

// === reject: gives back the number of days without a rise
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
    depths.len() - count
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

// === reject: leaves out the last day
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
    for day in 1..depths.len().max(2) - 1 {
        if depths[day] > depths[day - 1] {
            count += 1;
        }
    }
    count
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

// === reject: begins at the third day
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
    for day in 2..depths.len() {
        if depths[day] > depths[day - 1] {
            count += 1;
        }
    }
    count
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

// === reject: counts in one byte
// This one is finished. Use it in best_days.
pub fn total(depths: &[i32]) -> i32 {
    let mut sum = 0;
    for depth in depths {
        sum += depth;
    }
    sum
}

pub fn rises(depths: &[i32]) -> usize {
    let mut count: u8 = 0;
    for day in 1..depths.len() {
        if depths[day] > depths[day - 1] {
            count = count.wrapping_add(1);
        }
    }
    count as usize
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

// === reject: compares with the first day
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
        if depths[day] > depths[0] {
            count += 1;
        }
    }
    count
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

// === reject: panics for an empty list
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
    for i in 0..depths.len() - 1 {
        if depths[i + 1] > depths[i] {
            count += 1;
        }
    }
    count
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

// === reject: finds the smallest total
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = total(&depths[..days]);
    for start in 0..=depths.len() - days {
        let sum = total(&depths[start..start + days]);
        if sum < best {
            best = sum;
        }
    }
    best
}

// === reject: finds the position of the best part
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = total(&depths[..days]);
    let mut place = 0;
    for start in 0..=depths.len() - days {
        let sum = total(&depths[start..start + days]);
        if sum > best {
            best = sum;
            place = start as i32;
        }
    }
    place
}

// === reject: takes the first days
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    total(&depths[..days])
}

// === reject: takes one day too many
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = total(&depths[..days]);
    for start in 0..depths.len() - days {
        let sum = total(&depths[start..=start + days]);
        if sum > best { best = sum; }
    }
    best
}

// === reject: adds the largest numbers, wherever they are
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut sorted = depths.to_vec();
    sorted.sort();
    total(&sorted[depths.len() - days..])
}

// === reject: jumps from part to part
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = total(&depths[..days]);
    let mut start = 0;
    while start + days <= depths.len() {
        best = best.max(total(&depths[start..start + days]));
        start += days;
    }
    best
}

// === reject: begins with -1000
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

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = -1000;
    for start in 0..=depths.len() - days {
        let sum = total(&depths[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}

// === reject: rises: also when equal
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; for i in 1..depths.len() { if depths[i] >= depths[i - 1] { n += 1; } } n }

// === reject: rises: falls
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; for i in 1..depths.len() { if depths[i] < depths[i - 1] { n += 1; } } n }

// === reject: rises: begins with 0 as the day before
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; let mut last = 0; for d in depths { if *d > last { n += 1; } last = *d; } n }

// === reject: rises: panics for an empty list
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; for i in 0..depths.len() - 1 { if depths[i + 1] > depths[i] { n += 1; } } n }

// === reject: rises: leaves out the last day
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; for i in 1..depths.len() { if i + 1 < depths.len() && depths[i] > depths[i - 1] { n += 1; } } n }

// === reject: rises: leaves out the second day
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; for i in 2..depths.len() { if depths[i] > depths[i - 1] { n += 1; } } n }

// === reject: rises: higher than all before
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; let mut top = 1001; for d in depths { if top == 1001 { top = *d; } else if *d > top { n += 1; top = *d; } } n }

// === reject: rises: groups of rising days
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; let mut up = false; for i in 1..depths.len() { let now = depths[i] > depths[i - 1]; if now && !up { n += 1; } up = now; } n }

// === reject: rises: at most 255
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0u8; for i in 1..depths.len() { if depths[i] > depths[i - 1] { n = n.wrapping_add(1); } } n as usize }

// === reject: rises: at most 999 numbers
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(depths: &[i32], days: usize) -> i32 { let mut best = total(&depths[..days]); for i in 0..=depths.len() - days { let t = total(&depths[i..i + days]); if t > best { best = t; } } best }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; for i in 1..depths.len().min(999) { if depths[i] > depths[i - 1] { n += 1; } } n }

// === reject: best_days: starts at 0
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut best = 0; for i in 0..=list.len() - days { let t = total(&list[i..i + days]); if t > best { best = t; } } best }

// === reject: best_days: starts at -1000
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut best = -1000; for i in 0..=list.len() - days { let t = total(&list[i..i + days]); if t > best { best = t; } } best }

// === reject: best_days: starts at -100 000
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut best = -100_000; for i in 0..=list.len() - days { let t = total(&list[i..i + days]); if t > best { best = t; } } best }

// === reject: best_days: leaves out the last days
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut best = total(&list[..days]); for i in 0..list.len() - days { let t = total(&list[i..i + days]); if t > best { best = t; } } best }

// === reject: best_days: leaves out the first days
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { if list.len() == days { return total(list); } let mut best = i32::MIN; for i in 1..=list.len() - days { let t = total(&list[i..i + days]); if t > best { best = t; } } best }

// === reject: best_days: the largest numbers, not in a row
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut v = list.to_vec(); v.sort(); total(&v[v.len() - days..]) }

// === reject: best_days: steps by whole groups
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { list.chunks_exact(days).map(total).max().unwrap() }

// === reject: best_days: the best run up to that many days
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { (1..=days).flat_map(|n| list.windows(n).map(total)).max().unwrap() }

// === reject: best_days: the start instead of the total
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut best = 0; for i in 0..=list.len() - days { if total(&list[i..i + days]) > total(&list[best..best + days]) { best = i; } } best as i32 }

// === reject: best_days: one day too few
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let mut best = i32::MIN; for i in 0..=list.len() - days { let t = total(&list[i..i + days - 1]); if t > best { best = t; } } best }

// === reject: best_days: through i16
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { list.windows(days).map(|w| w.iter().fold(0i16, |s, x| s.wrapping_add(*x as i16)) as i32).max().unwrap() }

// === reject: best_days: at most 500 days
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(list: &[i32], days: usize) -> i32 { let d = days.min(500); list.windows(d).map(total).max().unwrap() }

// === reject: rises: pairs that do not overlap
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(depths: &[i32]) -> usize { depths.chunks_exact(2).filter(|w| w[1] > w[0]).count() }

// === reject: rises: the sum of the rises
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(depths: &[i32]) -> usize { let mut n = 0; for i in 1..depths.len() { if depths[i] > depths[i - 1] { n += (depths[i] - depths[i - 1]) as usize; } } n }

// === reject: rises: higher than the first
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(depths: &[i32]) -> usize { depths.iter().filter(|d| **d > depths[0]).count() }

// === reject: rises: the first day counts
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn best_days(list: &[i32], days: usize) -> i32 { list.windows(days).map(total).max().unwrap() }

pub fn rises(depths: &[i32]) -> usize { if depths.is_empty() { return 0; } 1 + depths.windows(2).filter(|w| w[1] > w[0]).count() }

// === reject: best_days: the last total
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(d: &[i32], days: usize) -> i32 { let mut best = 0; for i in 0..=d.len() - days { best = total(&d[i..i + days]); } best }

// === reject: best_days: the smallest
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(d: &[i32], days: usize) -> i32 { d.windows(days).map(total).min().unwrap() }

// === reject: best_days: the best days however many
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(d: &[i32], _days: usize) -> i32 { let mut best = d[0]; for i in 0..d.len() { for k in i + 1..=d.len().min(i + 50) { best = best.max(total(&d[i..k])); } } best }

// === reject: best_days: goes round the end
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(d: &[i32], days: usize) -> i32 { let mut best = i32::MIN; for i in 0..d.len() { let mut s = 0; for k in 0..days { s += d[(i + k) % d.len()]; } best = best.max(s); } best }

// === reject: best_days: a part that is too short at the end
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(d: &[i32], days: usize) -> i32 { let mut best = i32::MIN; for i in 0..d.len() { best = best.max(total(&d[i..(i + days).min(d.len())])); } best }

// === reject: best_days: all without a sign
pub fn total(depths: &[i32]) -> i32 { let mut sum = 0; for depth in depths { sum += depth; } sum }

pub fn rises(depths: &[i32]) -> usize { depths.windows(2).filter(|w| w[1] > w[0]).count() }

pub fn best_days(d: &[i32], days: usize) -> i32 { d.windows(days).map(|w| w.iter().map(|n| n.abs()).sum()).max().unwrap() }
