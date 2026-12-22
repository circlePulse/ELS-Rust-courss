pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let marks = "#".repeat(filled);
    let rest = "-".repeat(width - filled);
    format!("[{marks}{rest}]")
}
