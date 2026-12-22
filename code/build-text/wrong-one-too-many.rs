pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i <= filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}
