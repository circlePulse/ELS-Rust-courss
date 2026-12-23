pub fn swap_seats(names: &mut Vec<String>, a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut Vec<i32>, from: usize, to: usize) {
    if from != to {
        bags[to] += bags[from];
    }
}
