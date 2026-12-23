pub fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

pub fn longest_word(text: &str) -> &str {
    text.split_whitespace().rev().max_by_key(|word| word.len()).unwrap_or("")
}

pub fn count_about(log: &str, word: &str) -> usize {
    log.lines().filter(|line| !line.starts_with('#') && line.contains(word)).count()
}

pub fn fields(line: &str) -> Vec<String> {
    line.split(',').map(|field| field.trim().to_string()).collect()
}

pub fn file_name(title: &str) -> String {
    let name = title.trim().to_lowercase().replace(' ', "-");
    if name.ends_with(".txt") { name } else { name + ".txt" }
}
