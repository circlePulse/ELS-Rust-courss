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
