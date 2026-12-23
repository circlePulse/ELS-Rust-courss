pub fn shorten(text: &str, most: usize) -> &str {
    match text.char_indices().nth(most) {
        Some((position, _)) => &text[..position],
        None => text,
    }
}

pub fn underlined(title: &str) -> String {
    format!("{title}\n{}", "=".repeat(title.chars().count()))
}

pub fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|word| word.chars().next()).collect()
}

pub fn is_plain(text: &str) -> bool {
    text.is_ascii()
}
