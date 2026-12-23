pub fn swap_seats(
    names: &mut Vec<String>,
    a: usize,
    b: usize,
) {
    let first = &mut names[a];
    let second = &mut names[b];
    let kept = first.clone();
    *first = second.clone();
    *second = kept;
}

pub fn move_bags(
    bags: &mut Vec<i32>,
    from: usize,
    to: usize,
) {
    let source = &mut bags[from];
    let target = &mut bags[to];
    *target += *source;
    *source = 0;
}
