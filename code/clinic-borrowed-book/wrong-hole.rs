pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = shelf[place].clone();
    shelf[place] = String::new();
    title
}
