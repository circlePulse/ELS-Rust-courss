pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    format!("Today we read {}.", shelf[place])
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let last = shelf.len() - 1;
    for i in place..last {
        shelf.swap(i, i + 1);
    }
    shelf.remove(last)
}
