pub fn shorten(text: &str, most: usize) -> &str {
    &text[..most]
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.len());
    format!("{title}\n{line}")
}
