pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    let first = &mut names[a];
    let second = &names[b];
    let kept = first.clone();
    *first = second.clone();
    names[b] = kept;
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}
