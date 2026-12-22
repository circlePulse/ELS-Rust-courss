pub fn countdown(from: u32) -> String {
    let mut text = String::from("Go!");
    for n in 1..=from {
        text = format!("{n} {text}");
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut inside = String::new();
    for i in 0..width {
        let mark = if i < filled { '#' } else { '-' };
        inside = format!("{inside}{mark}");
    }
    format!("[{inside}]")
}
