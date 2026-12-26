// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: two lines in the loop
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let count = counts.entry(String::from(word)).or_insert(0);
        *count += 1;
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

// === accept: get_mut and insert
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        if let Some(count) = counts.get_mut(word) {
            *count += 1;
        } else {
            counts.insert(word.to_string(), 1);
        }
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

// === accept: get and insert
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    for word in text.split_whitespace() {
        let before = counts.get(word).copied().unwrap_or(0);
        counts.insert(word.to_string(), before + 1);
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

// === accept: contains_key first
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups: HashMap<usize, Vec<String>> = HashMap::new();
    for name in names {
        if !groups.contains_key(&name.len()) {
            groups.insert(name.len(), Vec::new());
        }
        if let Some(group) = groups.get_mut(&name.len()) {
            group.push(name.to_string());
        }
    }
    groups
}

// === accept: or_default
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_default() += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups: HashMap<usize, Vec<String>> = HashMap::new();
    for name in names {
        groups.entry(name.len()).or_default().push(name.clone());
    }
    groups
}

// === accept: and_modify
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        counts.entry(word.to_string()).and_modify(|count| *count += 1).or_insert(1);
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

// === accept: fold
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    text.split_whitespace().fold(HashMap::new(), |mut counts, word| {
        *counts.entry(word.to_owned()).or_insert(0) += 1;
        counts
    })
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.entry(name.len()).or_insert(Vec::new()).push(name.clone());
    }
    groups
}

// === accept: or_insert_with
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.entry(name.len()).or_insert_with(Vec::new).push(name.clone());
    }
    groups
}

// === accept: take the group out and put it back
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups: HashMap<usize, Vec<String>> = HashMap::new();
    for name in names {
        let mut group = groups.remove(&name.len()).unwrap_or(vec![]);
        group.push(name.clone());
        groups.insert(name.len(), group);
    }
    groups
}

// === accept: split at every space and skip the empty parts
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split(|c: char| c.is_whitespace()) {
        if word.is_empty() {
            continue;
        }
        *counts.entry(word.to_string()).or_insert(0) += 1;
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

// === accept: a loop over the indexes
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for i in 0..names.len() {
        let name = &names[i];
        groups.entry(name.len()).or_insert(Vec::new()).push(name.clone());
    }
    groups
}

// === reject: starts with 1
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

// === reject: a new word doesn't count
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        if let Some(count) = counts.get_mut(word) {
            *count += 1;
        } else {
            counts.insert(word.to_string(), 0);
        }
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

// === reject: every count is 1
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        counts.insert(word.to_string(), 1);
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

// === reject: ignores capital letters
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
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

// === reject: takes signs off
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).or_insert(0) += 1;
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

// === reject: splits at single spaces
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split(' ') {
        *counts.entry(word.to_string()).or_insert(0) += 1;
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

// === reject: counts up to 255
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let count = counts.entry(word.to_string()).or_insert(0);
        *count = (*count + 1) % 256;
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

// === reject: only the last name of each length
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.insert(name.len(), vec![name.clone()]);
    }
    groups
}

// === reject: counts characters
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.entry(name.chars().count()).or_insert(Vec::new()).push(name.clone());
    }
    groups
}

// === reject: each name once
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        let group = groups.entry(name.len()).or_insert(Vec::new());
        if !group.contains(name) {
            group.push(name.clone());
        }
    }
    groups
}

// === reject: sorts the groups
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        let group = groups.entry(name.len()).or_insert(Vec::new());
        group.push(name.clone());
        group.sort();
    }
    groups
}

// === reject: leaves out empty names
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        if name.is_empty() {
            continue;
        }
        groups.entry(name.len()).or_insert(Vec::new()).push(name.clone());
    }
    groups
}

// === reject: new names at the start
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.entry(name.len()).or_insert(Vec::new()).insert(0, name.clone());
    }
    groups
}
