pub fn announce(shelf: &Vec<String>, index: usize) -> String {
    let title = &shelf[index];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, index: usize) -> String {
    shelf.remove(index);
    if index < shelf.len() {
        shelf[index].clone()
    } else {
        String::new()
    }
}
