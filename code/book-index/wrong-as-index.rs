use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            if !lines.contains(&(i + 1)) {
                lines.push(i + 1);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if line < lines.len() && lines[line] == line {
            words.push(word.clone());
        }
    }
    words
}
