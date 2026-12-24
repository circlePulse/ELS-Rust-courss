pub fn swap_seats(names: &mut [String], a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut [i32], from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}
