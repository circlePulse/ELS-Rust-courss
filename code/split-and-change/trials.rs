// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: earlier solution: library
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    depths.split_at(at)
}

pub fn raise(part: &mut [i32], by: i32) {
    part.iter_mut().for_each(|depth| *depth += by);
}

// === accept: earlier solution: window
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    let front = &depths[..at];
    let back = &depths[at..];
    (front, back)
}

pub fn raise(part: &mut [i32], by: i32) {
    for i in 0..part.len() {
        part[i] += by;
    }
}

// === accept: keeps the level of the day before
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === accept: names both parts and returns them
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    let before = &depths[0..at];
    let after = &depths[at..depths.len()];
    return (before, after);
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === accept: cuts with split_at
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    depths.split_at(at)
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === accept: raises by position
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    let mut i = 0;
    while i < part.len() {
        part[i] = part[i] + by;
        i += 1;
    }
}

// === accept: raises over a fresh loan
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in &mut *part {
        *depth = *depth + by;
    }
}

// === accept: raises with iter_mut
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part.iter_mut() {
        *depth += by;
    }
}

// === accept: gives other names to the parameters
pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) {
    (&list[..position], &list[position..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === accept: cut: two ranges
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { let front = &list[..position]; let back = &list[position..]; (front, back) }

// === accept: cut: split_at
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { list.split_at(position) }

// === accept: cut: full ranges
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { return (&list[0..position], &list[position..list.len()]); }

// === accept: cut: with a lifetime
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut<'a>(list: &'a [i32], position: usize) -> (&'a [i32], &'a [i32]) { (&list[..position], &list[position..]) }

// === accept: cut: special cases first
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { if position == 0 { return (&[], list); } if position == list.len() { return (list, &[]); } (&list[..=position - 1], &list[position..]) }

// === accept: raise: a loop
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { for number in part { *number += by; } }

// === accept: raise: positions
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { for i in 0..part.len() { part[i] = part[i] + by; } }

// === accept: raise: iter_mut and for_each
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { part.iter_mut().for_each(|n| *n += by) }

// === accept: raise: recursion
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { if part.len() > 0 { part[0] += by; raise(&mut part[1..], by); } }

// === accept: cut: names and return
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(depths: &[i32], position: usize) -> (&[i32], &[i32]) { let parts = (&depths[..position], &depths[position..]); return parts; }

// === accept: cut: any type
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut<T>(depths: &[T], position: usize) -> (&[T], &[T]) { (&depths[..position], &depths[position..]) }

// === accept: cut: match with split_at_checked
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(depths: &[i32], position: usize) -> (&[i32], &[i32]) { match depths.split_at_checked(position) { Some(parts) => parts, None => (depths, &[]) } }

// === accept: raise: while
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { let mut i = 0; while i < part.len() { part[i] += by; i += 1; } }

// === accept: raise: iter_mut
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) -> () { for n in part.iter_mut() { *n = *n + by; } }

// === reject: changes the order of the parts
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[at..], &depths[..at])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === reject: puts the number at the cut into both parts
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..=at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === reject: cuts from the end
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    let at = depths.len() - at;
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === reject: always cuts at 1
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    let _ = at;
    (&depths[..1], &depths[1..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === reject: lends the parts for changing
pub fn cut(depths: &mut [i32], at: usize) -> (&mut [i32], &mut [i32]) {
    depths.split_at_mut(at)
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === reject: forgets pub
pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth += by;
    }
}

// === reject: raises a copy
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    let mut copy = part.to_vec();
    for depth in &mut copy {
        *depth += by;
    }
}

// === reject: sets instead of adding
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        *depth = by;
    }
}

// === reject: leaves out the last number of the part
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for i in 1..part.len() {
        part[i - 1] += by;
    }
}

// === reject: raises only the first number
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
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

pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) -> i32 {
    for depth in part.iter_mut() {
        *depth += by;
    }
    total(part)
}

// === reject: ignores negative amounts
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    if by > 0 {
        for depth in part {
            *depth += by;
        }
    }
}

// === reject: leaves the numbers without a star
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&depths[..at], &depths[at..])
}

pub fn raise(part: &mut [i32], by: i32) {
    for depth in part {
        depth += by;
    }
}

// === reject: cut: the number at the position in both
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { (&list[..=position], &list[position..]) }

// === reject: cut: the number at the position in none
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { (&list[..position], &list[position + 1..]) }

// === reject: cut: turned round
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { (&list[position..], &list[..position]) }

// === reject: cut: counted from the end
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { let at = list.len() - position; (&list[..at], &list[at..]) }

// === reject: cut: panics at the end
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { let _ = list[position]; (&list[..position], &list[position..]) }

// === reject: cut: two lists
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (Vec<i32>, Vec<i32>) { (list[..position].to_vec(), list[position..].to_vec()) }

// === reject: cut: the back stops at 999
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(list: &[i32], position: usize) -> (&[i32], &[i32]) { (&list[..position], &list[position..list.len().min(position + 999)]) }

// === reject: raise: a whole list only
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut Vec<i32>, by: i32) { for number in part { *number += by; } }

// === reject: raise: sets instead of adding
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { for number in part { *number = by; } }

// === reject: raise: not the first
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { for i in 1..part.len() { part[i] += by; } }

// === reject: raise: never beyond 1000
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { for n in part { *n = (*n + by).min(1000); } }

// === reject: raise: never below -1000
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { for n in part { *n = (*n + by).max(-1000); } }

// === reject: raise: only upwards
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { if by > 0 { for n in part { *n += by; } } }

// === reject: raise: gives back the sum
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) -> i32 { let mut s = 0; for n in part { *n += by; s += *n; } s }

// === reject: raise: gives back the part
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) -> &mut [i32] { for n in part.iter_mut() { *n += by; } part }

// === reject: raise: at most 999
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { for n in part.iter_mut().take(999) { *n += by; } }

// === reject: cut: an empty first part at the end
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(depths: &[i32], position: usize) -> (&[i32], &[i32]) { if position >= depths.len() { return (&[], depths); } (&depths[..position], &depths[position..]) }

// === reject: cut: a position in an i32
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(depths: &[i32], position: i32) -> (&[i32], &[i32]) { (&depths[..position as usize], &depths[position as usize..]) }

// === reject: cut: an array of two
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(depths: &[i32], position: usize) -> [&[i32]; 2] { [&depths[..position], &depths[position..]] }

// === reject: cut: can be changed
pub fn raise(part: &mut [i32], by: i32) { for d in part { *d += by; } }

pub fn cut(depths: &mut [i32], position: usize) -> (&mut [i32], &mut [i32]) { depths.split_at_mut(position) }

// === reject: raise: a copy
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { let mut copy = part.to_vec(); for n in &mut copy { *n += by; } }

// === reject: raise: numbers up to 0 left out
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { for n in part { if *n > 0 { *n += by; } } }

// === reject: raise: each a bit more
pub fn cut(depths: &[i32], at: usize) -> (&[i32], &[i32]) { (&depths[..at], &depths[at..]) }

pub fn raise(part: &mut [i32], by: i32) { let mut b = by; for n in part { *n += b; b += by; } }
