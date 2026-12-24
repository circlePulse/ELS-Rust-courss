pub fn swap_seats(names: &mut [String], a: usize, b: usize) {
    names[a] = names[b].clone();
    names[b] = names[a].clone();
}

pub fn move_bags(bags: &mut [i32], from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}
