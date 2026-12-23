pub fn announce(shelf: &Vec<String>, index: usize) -> String {
    let title = shelf.remove(index);
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, index: usize) -> String {
    shelf.remove(index)
}
