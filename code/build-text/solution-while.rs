pub fn countdown(mut from: u32) -> String {
    let mut text = String::new();
    while from > 0 {
        text.push_str(&format!("{from} "));
        from -= 1;
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    while text.len() <= filled {
        text.push('#');
    }
    while text.len() <= width {
        text.push('-');
    }
    text.push(']');
    text
}
