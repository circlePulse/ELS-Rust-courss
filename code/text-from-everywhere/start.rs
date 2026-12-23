pub fn shorten(text: &str, most: usize) -> &str {
    &text[..most]
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in 0..title.len() {
        lines.push('=');
    }
    lines
}

// Write initials and is_plain here.
