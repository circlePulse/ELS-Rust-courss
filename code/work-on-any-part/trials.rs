// More right and wrong answers for the course check to try. Learners never see this file.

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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    let before = &depths[0..at];
    let after = &depths[at..depths.len()];
    return (before, after);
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

// === accept: cuts with split_at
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
    depths.split_at(at)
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = -1_000_000;
    for end in days..=depths.len() {
        let sum = total(&depths[end - days..end]);
        best = best.max(sum);
    }
    best
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === accept: raises by position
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
    (&depths[..at], &depths[at..])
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
    let mut i = 0;
    while i < part.len() {
        part[i] = part[i] + by;
        i += 1;
    }
}

// === accept: raises over a fresh loan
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
    (&depths[..at], &depths[at..])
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
    for depth in &mut *part {
        *depth = *depth + by;
    }
}

// === accept: raises with iter_mut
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
    (&depths[..at], &depths[at..])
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
    for depth in part.iter_mut() {
        *depth += by;
    }
}

// === accept: gives other names to the parameters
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

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) {
    (&list[..position], &list[position..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

// === reject: changes the order of the parts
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
    (&depths[at..], &depths[..at])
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

// === reject: puts the number at the cut into both parts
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
    (&depths[..=at], &depths[at..])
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

// === reject: cuts from the end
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
    let at = depths.len() - at;
    (&depths[..at], &depths[at..])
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

// === reject: always cuts at 1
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
    let _ = at;
    (&depths[..1], &depths[1..])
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

// === reject: lends the parts for changing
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

pub fn cut(depths: &mut [i32], at: usize) -> (&mut [i32], &mut [i32]) {
    depths.split_at_mut(at)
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

// === reject: forgets pub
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

fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    total(&depths[..days])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut best = total(&depths[..days]);
    for start in 0..depths.len() - days {
        let sum = total(&depths[start..=start + days]);
        if sum > best { best = sum; }
    }
    best
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn best_days(depths: &[i32], days: usize) -> i32 {
    let mut sorted = depths.to_vec();
    sorted.sort();
    total(&sorted[depths.len() - days..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === reject: raises a copy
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
    (&depths[..at], &depths[at..])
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
    let mut copy = part.to_vec();
    for depth in &mut copy {
        *depth += by;
    }
}

// === reject: sets instead of adding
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
    (&depths[..at], &depths[at..])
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
        *depth = by;
    }
}

// === reject: leaves out the last number of the part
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
    (&depths[..at], &depths[at..])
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
    for i in 1..part.len() {
        part[i - 1] += by;
    }
}

// === reject: raises only the first number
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
    (&depths[..at], &depths[at..])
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
    if part.len() > 0 {
        part[0] += by;
    }
}

// === reject: gives back the total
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
    (&depths[..at], &depths[at..])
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

pub fn raise(part: &mut [i32], by: i32) -> i32 {
    for depth in part.iter_mut() {
        *depth += by;
    }
    total(part)
}

// === reject: ignores negative amounts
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
    (&depths[..at], &depths[at..])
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
    if by > 0 {
        for depth in part {
            *depth += by;
        }
    }
}

// === reject: leaves the numbers without a star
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
    (&depths[..at], &depths[at..])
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
        depth += by;
    }
}
