use std::collections::{BTreeMap, HashMap};

pub fn index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut index = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = index.entry(word.to_lowercase()).or_insert(Vec::new());
            if !lines.contains(&(i + 1)) {
                lines.push(i + 1);
            }
        }
    }
    index
}

pub fn words_on(index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}
