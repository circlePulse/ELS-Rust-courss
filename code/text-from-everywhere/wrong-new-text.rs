pub fn shorten(text: &str, most: usize) -> String {
    let mut short = String::new();
    let mut count = 0;
    for letter in text.chars() {
        if count < most {
            short.push(letter);
        }
        count += 1;
    }
    short
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}")
}
