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
