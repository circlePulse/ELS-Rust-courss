pub fn swap_seats(names: &mut [String], a: usize, b: usize) {
    let kept = names[a].clone();
    names[a] = names[b].clone();
    names[b] = kept;
}

pub fn move_bags(bags: &mut [i32], from: usize, to: usize) {
    if from != to {
        bags[to] += bags[from];
        bags[from] = 0;
    }
}
