// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: compares with the last line
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            if lines.last() != Some(&(i + 1)) {
                lines.push(i + 1);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === accept: a variable for the number
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut number = 0;
    for line in text.lines() {
        number += 1;
        for word in line.to_lowercase().split_whitespace() {
            let lines = book_index.entry(word.to_string()).or_insert(Vec::new());
            if !lines.contains(&number) {
                lines.push(number);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === accept: get_mut and insert
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let key = word.to_lowercase();
            if let Some(lines) = book_index.get_mut(&key) {
                if !lines.contains(&(i + 1)) {
                    lines.push(i + 1);
                }
            } else {
                book_index.insert(key, vec![i + 1]);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === accept: lower case for the whole text
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let text = text.to_lowercase();
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_string()).or_insert(Vec::new());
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
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === accept: a set for each line
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        let mut words = std::collections::HashSet::new();
        for word in line.split_whitespace() {
            words.insert(word.to_lowercase());
        }
        for word in words {
            book_index.entry(word).or_insert(Vec::new()).push(i + 1);
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === accept: or_default and dedup
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (number, line) in (1..).zip(text.lines()) {
        for word in line.split_whitespace() {
            book_index.entry(word.to_lowercase()).or_default().push(number);
        }
    }
    for lines in book_index.values_mut() {
        lines.dedup();
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === accept: split at newlines
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.split('\n').enumerate() {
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
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === accept: a loop over the numbers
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
        for number in lines {
            if *number == line {
                words.push(word.to_string());
            }
        }
    }
    words
}

// === accept: a chain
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
    book_index.iter().filter(|(_, lines)| lines.contains(&line)).map(|(word, _)| word.clone()).collect()
}

// === accept: sorts once more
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
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words.sort();
    words
}

// === accept: binary_search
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
        if lines.binary_search(&line).is_ok() {
            words.push(word.clone());
        }
    }
    words
}

// === reject: lines from 0
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            if !lines.contains(&(i)) {
                lines.push(i);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === reject: a line several times
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            lines.push(i + 1);
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === reject: case matters
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_string()).or_insert(Vec::new());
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
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === reject: skips empty lines
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    let mut number = 0;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        number += 1;
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            if !lines.contains(&number) {
                lines.push(number);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === reject: only the first line
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            if lines.is_empty() {
                lines.push(i + 1);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === reject: only the last line
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            book_index.insert(word.to_lowercase(), vec![i + 1]);
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === reject: words instead of lines
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, word) in text.split_whitespace().enumerate() {
        book_index.entry(word.to_lowercase()).or_insert(Vec::new()).push(i + 1);
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === reject: splits at single spaces
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split(' ') {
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
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === reject: words_on finds the length of the list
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
        if lines.len() == line {
            words.push(word.clone());
        }
    }
    words
}

// === reject: words_on looks at the first line only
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
        if lines.first() == Some(&line) {
            words.push(word.clone());
        }
    }
    words
}

// === reject: words_on uses an index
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
        if line < lines.len() && lines[line] > 0 {
            words.push(word.clone());
        }
    }
    words
}

// === reject: words_on returns the words backwards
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
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words.reverse();
    words
}

// === reject: words_on stops at the first word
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
        if lines.contains(&line) {
            words.push(word.clone());
            break;
        }
    }
    words
}
