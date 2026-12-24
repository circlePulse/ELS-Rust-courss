// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: earlier solution: library
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    levels.split_at(at)
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    part.iter_mut().for_each(|level| *level += by);
}

// === accept: earlier solution: window
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    let front = &levels[..at];
    let back = &levels[at..];
    (front, back)
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for i in 0..part.len() {
        part[i] += by;
    }
}

// === accept: keeps the level of the day before
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}

// === accept: names both parts and returns them
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    let before = &levels[0..at];
    let after = &levels[at..levels.len()];
    return (before, after);
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}

// === accept: cuts with split_at
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    levels.split_at(at)
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}

// === accept: raises by position
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    let mut i = 0;
    while i < part.len() {
        part[i] = part[i] + by;
        i += 1;
    }
}

// === accept: raises over a fresh loan
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in &mut *part {
        *level = *level + by;
    }
}

// === accept: raises with iter_mut
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part.iter_mut() {
        *level += by;
    }
}

// === accept: gives other names to the parameters
pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) {
    (&list[..position], &list[position..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}

// === accept: cut: two ranges
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { let front = &list[..position]; let back = &list[position..]; (front, back) }

// === accept: cut: split_at
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { list.split_at(position) }

// === accept: cut: full ranges
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { return (&list[0..position], &list[position..list.len()]); }

// === accept: cut: with a lifetime
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut<'a>(list: &'a [i32], position: usize) -> (&'a [i32], &'a [i32]) { (&list[..position], &list[position..]) }

// === accept: cut: special cases first
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { if position == 0 { return (&[], list); } if position == list.len() { return (list, &[]); } (&list[..=position - 1], &list[position..]) }

// === accept: add_to_all: a loop
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { for number in part { *number += by; } }

// === accept: add_to_all: positions
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { for i in 0..part.len() { part[i] = part[i] + by; } }

// === accept: add_to_all: iter_mut and for_each
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { part.iter_mut().for_each(|n| *n += by) }

// === accept: add_to_all: recursion
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { if part.len() > 0 { part[0] += by; add_to_all(&mut part[1..], by); } }

// === accept: cut: names and return
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(levels: &[i32], position: usize) -> (&[i32], &[i32]) { let parts = (&levels[..position], &levels[position..]); return parts; }

// === accept: cut: any type
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut<T>(levels: &[T], position: usize) -> (&[T], &[T]) { (&levels[..position], &levels[position..]) }

// === accept: cut: match with split_at_checked
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(levels: &[i32], position: usize) -> (&[i32], &[i32]) { match levels.split_at_checked(position) { Some(parts) => parts, None => (levels, &[]) } }

// === accept: add_to_all: while
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { let mut i = 0; while i < part.len() { part[i] += by; i += 1; } }

// === accept: add_to_all: iter_mut
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) -> () { for n in part.iter_mut() { *n = *n + by; } }

// === reject: changes the order of the parts
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[at..], &levels[..at])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}

// === reject: puts the number at the cut into both parts
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..=at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}

// === reject: cuts from the end
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    let at = levels.len() - at;
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}

// === reject: always cuts at 1
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    let _ = at;
    (&levels[..1], &levels[1..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}

// === reject: lends the parts for changing
pub fn cut(levels: &mut [i32], at: usize) -> (&mut [i32], &mut [i32]) {
    levels.split_at_mut(at)
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}

// === reject: forgets pub
pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}

// === reject: raises a copy
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    let mut copy = part.to_vec();
    for level in &mut copy {
        *level += by;
    }
}

// === reject: sets instead of adding
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level = by;
    }
}

// === reject: leaves out the last number of the part
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for i in 1..part.len() {
        part[i - 1] += by;
    }
}

// === reject: raises only the first number
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    if part.len() > 0 {
        part[0] += by;
    }
}

// === reject: gives back the total
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) -> i32 {
    for level in part.iter_mut() {
        *level += by;
    }
    total(part)
}

// === reject: ignores negative amounts
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    if by > 0 {
        for level in part {
            *level += by;
        }
    }
}

// === reject: leaves the numbers without a star
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        level += by;
    }
}

// === reject: cut: the number at the position in both
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { (&list[..=position], &list[position..]) }

// === reject: cut: the number at the position in none
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { (&list[..position], &list[position + 1..]) }

// === reject: cut: turned round
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { (&list[position..], &list[..position]) }

// === reject: cut: counted from the end
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { let at = list.len() - position; (&list[..at], &list[at..]) }

// === reject: cut: panics at the end
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { let _ = list[position]; (&list[..position], &list[position..]) }

// === reject: cut: two lists
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (Vec<i32>, Vec<i32>) { (list[..position].to_vec(), list[position..].to_vec()) }

// === reject: cut: the back stops at 999
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { (&list[..position], &list[position..list.len().min(position + 999)]) }

// === reject: add_to_all: a whole list only
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut Vec<i32>, by: i32) { for number in part { *number += by; } }

// === reject: add_to_all: sets instead of adding
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { for number in part { *number = by; } }

// === reject: add_to_all: not the first
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { for i in 1..part.len() { part[i] += by; } }

// === reject: add_to_all: never beyond 1000
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { for n in part { *n = (*n + by).min(1000); } }

// === reject: add_to_all: never below -1000
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { for n in part { *n = (*n + by).max(-1000); } }

// === reject: add_to_all: only upwards
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { if by > 0 { for n in part { *n += by; } } }

// === reject: add_to_all: gives back the sum
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) -> i32 { let mut s = 0; for n in part { *n += by; s += *n; } s }

// === reject: add_to_all: gives back the part
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) -> &mut [i32] { for n in part.iter_mut() { *n += by; } part }

// === reject: add_to_all: at most 999
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { for n in part.iter_mut().take(999) { *n += by; } }

// === reject: cut: an empty first part at the end
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(levels: &[i32], position: usize) -> (&[i32], &[i32]) { if position >= levels.len() { return (&[], levels); } (&levels[..position], &levels[position..]) }

// === reject: cut: a position in an i32
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(levels: &[i32], position: i32) -> (&[i32], &[i32]) { (&levels[..position as usize], &levels[position as usize..]) }

// === reject: cut: an array of two
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(levels: &[i32], position: usize) -> [&[i32]; 2] { [&levels[..position], &levels[position..]] }

// === reject: cut: can be changed
pub fn add_to_all(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(levels: &mut [i32], position: usize) -> (&mut [i32], &mut [i32]) { levels.split_at_mut(position) }

// === reject: add_to_all: a copy
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { let mut copy = part.to_vec(); for n in &mut copy { *n += by; } }

// === reject: add_to_all: numbers up to 0 left out
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { for n in part { if *n > 0 { *n += by; } } }

// === reject: add_to_all: each a bit more
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) { (&levels[..at], &levels[at..]) }

pub fn add_to_all(part: &mut [i32], by: i32) { let mut b = by; for n in part { *n += b; b += by; } }
