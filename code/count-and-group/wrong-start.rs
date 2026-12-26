use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(1) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.entry(name.len()).or_insert(Vec::new()).push(name.clone());
    }
    groups
}
