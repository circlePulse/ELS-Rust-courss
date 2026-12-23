// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: stops early for the same seat
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    if a == b {
        return;
    }
    names.swap(b, a);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    if from == to {
        return;
    }
    bags[to] += bags[from];
    bags[from] = 0;
}

// === accept: clones both names first
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let first = names[a].clone();
    let second = names[b].clone();
    names[a] = second;
    names[b] = first;
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === accept: clones the other one first
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let kept = names[b].clone();
    names[b] = names[a].clone();
    names[a] = kept;
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === accept: adds up first
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    if from != to {
        let sum = bags[from] + bags[to];
        bags[from] = 0;
        bags[to] = sum;
    }
}

// === accept: empties by subtracting
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[to] += count;
    bags[from] -= count;
}

// === accept: writes the sum last
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    let there = bags[to];
    bags[to] = there + count;
}

// === accept: references one after the other
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let source = &mut bags[from];
    let count = *source;
    *source = 0;
    let target = &mut bags[to];
    *target += count;
}

// === accept: mem::take and replace
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let first = std::mem::take(&mut names[a]);
    let second = std::mem::replace(&mut names[b], first);
    if a != b {
        names[a] = second;
    }
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = std::mem::take(&mut bags[from]);
    bags[to] += count;
}

// === accept: splits the list in two
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    if a == b {
        return;
    }
    let (low, high) = if a < b { (a, b) } else { (b, a) };
    let (left, right) = names.split_at_mut(high);
    std::mem::swap(&mut left[low], &mut right[0]);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === accept: works on a clone and replaces the list
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let mut new = names.clone();
    new[a] = names[b].clone();
    new[b] = names[a].clone();
    *names = new;
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === accept: goes through all seats
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let first = names[a].clone();
    let second = names[b].clone();
    for i in 0..names.len() {
        if i == a {
            names[i] = second.clone();
        } else if i == b {
            names[i] = first.clone();
        }
    }
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    if from != to {
        for _ in 0..bags[from] {
            bags[from] -= 1;
            bags[to] += 1;
        }
    }
}

// === accept: asks a helper
fn take(bags: &mut Vec<i32>, seat: usize) -> i32 {
    let count = bags[seat];
    bags[seat] = 0;
    count
}

pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = take(bags, from);
    bags[to] += count;
}

// === reject: changes nothing
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let first = &mut names[a];
    let second = &mut names[b];
    let kept = first.clone();
    *first = second.clone();
    *second = kept;
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let source = &mut bags[from];
    let target = &mut bags[to];
    *target += *source;
    *source = 0;
}

// === reject: repairs only the names
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let source = &mut bags[from];
    let target = &mut bags[to];
    *target += *source;
    *source = 0;
}

// === reject: swaps the bags too
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    bags.swap(from, to);
}

// === reject: doubles the bags on the same seat
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[to] += count;
    if from != to {
        bags[from] = 0;
    }
}

// === reject: empties the wrong seat
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    if from != to {
        bags[from] += bags[to];
        bags[to] = 0;
    }
}

// === reject: sets the seat to 0 twice
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[to] += count;
    bags[from] = 0;
}

// === reject: moves only one bag
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    if from != to && bags[from] > 0 {
        bags[from] -= 1;
        bags[to] += 1;
    }
}

// === reject: changes only one name
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names[a] = names[b].clone();
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === reject: swaps only neighbours
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    if a + 1 == b || b + 1 == a {
        names.swap(a, b);
    }
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === reject: swaps in a clone
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let mut names = names.clone();
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === reject: takes the name out without a clone
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let kept = names[a];
    names[a] = names[b];
    names[b] = kept;
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === reject: takes one out and puts it in the other place
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let name = names.remove(a);
    names.insert(b, name);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === reject: empties the names
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let kept = names[a].clone();
    names[a] = String::new();
    names[b] = kept;
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === reject: swaps twice
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
    names.swap(b, a);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}

// === reject: counts the bags in one byte
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from] as u8;
    bags[from] = 0;
    bags[to] += count as i32;
}

// === accept: swap_seats: swap
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }

// === accept: swap_seats: two clones
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let first = names[a].clone(); let second = names[b].clone(); names[a] = second; names[b] = first; }

// === accept: swap_seats: one clone
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let first = names[a].clone(); names[a] = names[b].clone(); names[b] = first; }

// === accept: swap_seats: mem::take
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { if a == b { return; } let first = std::mem::take(&mut names[a]); let second = std::mem::replace(&mut names[b], first); names[a] = second; }

// === accept: swap_seats: mem::take without a special case
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let first = std::mem::take(&mut names[a]); let second = std::mem::take(&mut names[b]); names[b] = first; if a != b { names[a] = second; } }

// === accept: swap_seats: as a slice
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names[..].swap(b, a) }

// === accept: swap_seats: split_at_mut
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { if a == b { return; } let (low, high) = if a < b { (a, b) } else { (b, a) }; let (x, y) = names.split_at_mut(high); std::mem::swap(&mut x[low], &mut y[0]); }

// === accept: swap_seats: a new list
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let mut new = Vec::new(); for i in 0..names.len() { if i == a { new.push(names[b].clone()); } else if i == b { new.push(names[a].clone()); } else { new.push(names[i].clone()); } } *names = new; }

// === accept: swap_seats: remove and insert
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { if a == b { return; } let (low, high) = (a.min(b), a.max(b)); let last = names.remove(high); let first = names.remove(low); names.insert(low, last); names.insert(high, first); }

// === accept: swap_seats: a clone of the list
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let old = names.clone(); names[a] = old[b].clone(); names[b] = old[a].clone(); }

// === reject: swap_seats: the kept name is lost
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names[a] = names[b].clone(); names[b] = names[a].clone(); }

// === reject: swap_seats: only one place
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names[a] = names[b].clone(); }

// === reject: swap_seats: does nothing
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let _ = (names, a, b); }

// === accept: swap_seats: takes both, puts them back in the same order
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let first = std::mem::take(&mut names[a]); let second = std::mem::take(&mut names[b]); names[a] = second; names[b] = first; }

// === reject: swap_seats: remove and insert, wrong if a > b
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let x = names.remove(a); names.insert(b, x); }

// === reject: swap_seats: panics for the same seat
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let (low, high) = (a.min(b), a.max(b)); let (x, y) = names.split_at_mut(high); std::mem::swap(&mut x[low], &mut y[0]); }

// === reject: swap_seats: only if a < b
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { if a < b { names.swap(a, b); } }

// === reject: swap_seats: in a copy
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let mut n = names.clone(); n.swap(a, b); }

// === reject: swap_seats: turns the part between round
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let (low, high) = (a.min(b), a.max(b)); names[low..=high].reverse(); }

// === reject: swap_seats: swap_remove twice
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let x = names.swap_remove(a); names.push(x); let _ = b; }

// === reject: swap_seats: first and last
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let n = names.len(); names.swap(0, n - 1); let _ = (a, b); }

// === reject: swap_seats: trims the names
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); names[a] = names[a].trim().to_string(); }

// === reject: swap_seats: looks for the names
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let (x, y) = (names[a].clone(), names[b].clone()); for n in names.iter_mut() { if *n == x { *n = y.clone(); } else if *n == y { *n = x.clone(); } } }

// === accept: move_bags: special case first
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }

// === accept: move_bags: copy, zero, then add
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let n = bags[from]; bags[from] = 0; bags[to] += n; }

// === accept: move_bags: return early
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from == to { return; } bags[to] += bags[from]; bags[from] = 0; }

// === accept: move_bags: loans one after the other
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from == to { return; } let source = &mut bags[from]; let n = *source; *source = 0; let target = &mut bags[to]; *target += n; }

// === accept: move_bags: mem::take
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let n = std::mem::take(&mut bags[from]); bags[to] += n; }

// === accept: move_bags: minus
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let n = bags[from]; bags[to] += n; bags[from] -= n; }

// === accept: move_bags: split_at_mut
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from < to { let (x, y) = bags.split_at_mut(to); y[0] += x[from]; x[from] = 0; } else if to < from { let (x, y) = bags.split_at_mut(from); x[to] += y[0]; y[0] = 0; } }

// === accept: move_bags: a match on the same seat
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let sum = bags[from] + bags[to]; if from == to { return; } bags[from] = 0; bags[to] = sum; }

// === reject: move_bags: 0 for the same seat
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let n = bags[from]; bags[to] += n; bags[from] = 0; }

// === reject: move_bags: twice for the same seat
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let n = bags[from]; bags[to] += n; if from != to { bags[from] = 0; } }

// === reject: move_bags: does not empty it
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from == to { return; } bags[to] += bags[from]; }

// === reject: move_bags: replaces instead of adding
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from == to { return; } bags[to] = bags[from]; bags[from] = 0; }

// === reject: move_bags: swaps
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { bags.swap(from, to); }

// === reject: move_bags: the wrong way round
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from == to { return; } bags[from] += bags[to]; bags[to] = 0; }

// === reject: move_bags: one bag only
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from == to || bags[from] == 0 { return; } bags[to] += 1; bags[from] -= 1; }

// === reject: move_bags: at most 1000 on a seat
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from == to { return; } let n = bags[from]; bags[from] = 0; bags[to] = (bags[to] + n).min(1000); }

// === reject: move_bags: does nothing
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let _ = (bags, from, to); }

// === reject: move_bags: not if the target is empty
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from == to || bags[to] == 0 { return; } let n = bags[from]; bags[from] = 0; bags[to] += n; }

// === reject: move_bags: removes the seat
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from == to { return; } bags[to] += bags[from]; bags.remove(from); }

// === reject: move_bags: only if from < to
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from < to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }

// === accept: swap_seats: two takes in the same order
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let first = std::mem::take(&mut names[a]); let second = std::mem::take(&mut names[b]); names[a] = second; names[b] = first; }

// === accept: swap_seats: mem::replace
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let second = names[b].clone(); let first = std::mem::replace(&mut names[a], second); names[b] = first; }

// === accept: swap_seats: a pattern with get_disjoint_mut
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { if let Ok([x, y]) = names.get_disjoint_mut([a, b]) { std::mem::swap(x, y); } }

// === accept: swap_seats: swap in a slice
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let all: &mut [String] = names; all.swap(a, b); }

// === reject: swap_seats: two takes, the first put back first
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let first = std::mem::take(&mut names[a]); let second = std::mem::take(&mut names[b]); names[b] = first; names[a] = second; }

// === reject: swap_seats: push without pop
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let first = names[a].clone(); names.push(first); let e = names.len() - 1; names[a] = names[b].clone(); names[b] = names[e].clone(); }

// === reject: swap_seats: insert instead of replace
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { if from != to { let n = bags[from]; bags[from] = 0; bags[to] += n; } }
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { let first = names.remove(a); let second = names.remove(if b > a { b - 1 } else if b == a { names.len() } else { b }); names.insert(a, second); names.insert(b, first); }

// === accept: move_bags: a loop bag by bag
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { while from != to && bags[from] > 0 { bags[from] -= 1; bags[to] += 1; } }

// === accept: move_bags: mem::replace
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let n = std::mem::replace(&mut bags[from], 0); bags[to] = bags[to] + n; }

// === accept: move_bags: a clone of the list
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let old = bags.clone(); bags[from] = 0; bags[to] += old[from]; }

// === reject: move_bags: a clone of the list, 0 last
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let old = bags.clone(); bags[to] += old[from]; bags[from] = 0; }

// === reject: move_bags: a clone of the list, twice for the same
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let old = bags.clone(); bags[from] = 0; bags[to] = old[to] + old[from]; }

// === reject: move_bags: empty seats closed
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) { names.swap(a, b); }
pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) { let n = bags[from]; bags[from] = 0; bags[to] += n; bags.retain(|b| *b > 0); }

// === accept: one loan at a time, whole answer
pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let kept = names[a].clone();
    let other = names[b].clone();
    let first = &mut names[a];
    *first = other;
    let second = &mut names[b];
    *second = kept;
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let source = &mut bags[from];
    let count = *source;
    *source = 0;
    let target = &mut bags[to];
    *target += count;
}
