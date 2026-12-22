// === reject: same_length only compares the last two digits of the lengths
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() % 100 == b.len() % 100
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}

// === reject: total_length counts a text only once if it comes twice
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut seen: Vec<&String> = Vec::new();
    for word in words {
        if !seen.contains(&word) {
            seen.push(word);
        }
    }
    seen.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}

// === reject: count_longer stops at the first text that is not longer
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().take_while(|word| word.len() > limit).count()
}

// === reject: total_length adds one for every text, as if there were spaces between them
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.join(" ").len()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}

// === reject: count_longer counts equal texts once
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut longer: Vec<&String> = words.iter().filter(|word| word.len() > limit).collect();
    longer.dedup();
    longer.len()
}

// === reject: same_length says true for an empty text and one of 1000 bytes
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() % 1000 == b.len() % 1000
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}

// === reject: total_length is remembered by the number of texts
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static KNOWN: RefCell<HashMap<usize, usize>> = RefCell::new(HashMap::new());
}

pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    KNOWN.with(|known| *known.borrow_mut().entry(words.len()).or_insert_with(|| words.iter().map(|word| word.len()).sum()))
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}
