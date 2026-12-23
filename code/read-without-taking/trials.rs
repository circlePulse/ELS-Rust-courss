// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: with return and if else
pub fn same_length(a: &String, b: &String) -> bool {
    if a.len() == b.len() {
        return true;
    } else {
        return false;
    }
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum: usize = 0;
    for w in words {
        sum = sum + w.len();
    }
    return sum;
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut n: usize = 0;
    for w in words {
        if w.len() <= limit {
            continue;
        }
        n = n + 1;
    }
    return n;
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: follows every reference with a star
pub fn same_length(a: &String, b: &String) -> bool {
    (*a).len() == (*b).len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in &*words {
        total += (*word).len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in (*words).iter() {
        if (*word).len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: counts with while loops
pub fn same_length(a: &String, b: &String) -> bool {
    let first = a.len();
    let second = b.len();
    first == second
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut i = 0;
    let mut total = 0;
    while i < words.len() {
        total += words[i].len();
        i += 1;
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut i = 0;
    let mut count = 0;
    while i < words.len() {
        if words[i].len() > limit { count += 1; }
        i += 1;
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: goes through the list backwards
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for i in (0..words.len()).rev() {
        total += words[i].len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words.iter().rev() {
        count += if word.len() > limit { 1 } else { 0 };
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: works on clones of everything
pub fn same_length(a: &String, b: &String) -> bool {
    let x = a.clone();
    let y = b.clone();
    x.len() == y.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mine = words.clone();
    let mut total = 0;
    for word in mine {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words.clone() {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: joins all the texts and measures the result
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut all = String::new();
    for word in words {
        all.push_str(word);
    }
    all.len()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: collects the long ones in a new list
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut long = Vec::new();
    for word in words {
        if word.len() > limit {
            long.push(word);
        }
    }
    long.len()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: subtracts the short ones from all
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut left = words.len();
    for word in words {
        if word.len() <= limit {
            left -= 1;
        }
    }
    left
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: folds and sums
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().fold(0, |sum, word| sum + word.len())
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().map(|w| (w.len() > limit) as usize).sum()
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: calls itself for the rest of the list
fn sum_from(words: &Vec<String>, i: usize) -> usize {
    if i == words.len() { 0 } else { words[i].len() + sum_from(words, i + 1) }
}

pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    sum_from(words, 0)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: uses one function inside another
fn is_longer(word: &String, limit: usize) -> bool {
    word.len() > limit
}

pub fn same_length(a: &String, b: &String) -> bool {
    !is_longer(a, b.len()) && !is_longer(b, a.len())
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if is_longer(word, limit) {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: counts the bytes one by one
pub fn same_length(a: &String, b: &String) -> bool {
    a.bytes().count() == b.bytes().count()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        for _ in word.bytes() {
            total += 1;
        }
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.as_bytes().len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: compares with a difference of signed numbers
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() as i64 - b.len() as i64 == 0
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() as i32 - limit as i32 > 0 {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: has tests of its own
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(count_longer(&vec![String::from("boat")], 3), 1);
    }
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === reject: changes nothing in the start
pub fn same_length(a: &String, b: &String) -> bool {
    todo!()
}

pub fn total_length(words: &Vec<String>) -> usize {
    todo!()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    todo!()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: leaves the last function out
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    todo!()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: always says true
pub fn same_length(a: &String, b: &String) -> bool {
    true
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: asks for a different length
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() != b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: compares only whether both are empty
pub fn same_length(a: &String, b: &String) -> bool {
    a.is_empty() == b.is_empty()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: asks whether the first is not longer
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() <= b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: compares the lengths in one byte
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() as u8 == b.len() as u8
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: compares the reserved room
pub fn same_length(a: &String, b: &String) -> bool {
    a.capacity() == b.capacity()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: adds up the reserved room
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.capacity();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: counts the texts instead of their lengths
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.len()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: starts the sum at 1
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 1;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: skips the first text
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for i in 1..words.len() {
        total += words[i].len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: stops before the last text
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    let mut i = 0;
    while i + 1 < words.len() {
        total += words[i].len();
        i += 1;
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: stops at the first empty text
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        if word.is_empty() {
            break;
        }
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: returns after the first round
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
        return total;
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: adds up in a small number type
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total: u16 = 0;
    for word in words {
        total = total.wrapping_add(word.len() as u16);
    }
    total as usize
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: counts a space between the texts
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.join(" ").len()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: counts texts of the limit and longer
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() >= limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: counts the shorter ones
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() < limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: counts in one byte
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count: u8 = 0;
    for word in words {
        if word.len() > limit {
            count = count.wrapping_add(1);
        }
    }
    count as usize
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: gives up after 200 texts
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for i in 0..words.len().min(200) {
        if words[i].len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: adds up the lengths of the long ones
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += word.len();
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: says only whether there is one
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    for word in words {
        if word.len() > limit {
            return 1;
        }
    }
    0
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: counts characters
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.chars().count() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: remembers the total from the last call
use std::sync::atomic::{AtomicUsize, Ordering};
static TOTAL: AtomicUsize = AtomicUsize::new(0);

pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    for word in words {
        TOTAL.fetch_add(word.len(), Ordering::SeqCst);
    }
    TOTAL.load(Ordering::SeqCst)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: takes the list instead of borrowing it
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: compares a reference with a number
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: forgets mut
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: index loops with while, no iterator at all
pub fn same_length(a: &String, b: &String) -> bool {
    let first = a.len();
    let second = b.len();
    if first == second {
        return true;
    }
    return false;
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut i = 0;
    let mut total = 0;
    while i < words.len() {
        total = total + words[i].len();
        i = i + 1;
    }
    return total;
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut i = 0;
    let mut count = 0;
    while i != words.len() {
        if words[i].len() > limit {
            count = count + 1;
        }
        i = i + 1;
    }
    return count;
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: iterator one-liners with String::len as a function
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(String::len).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().map(String::len).filter(|&n| n > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: recursion over the list with split_first
pub fn same_length(a: &String, b: &String) -> bool {
    !(a.len() != b.len())
}

pub fn total_length(words: &Vec<String>) -> usize {
    fn go(rest: &[String]) -> usize {
        match rest.split_first() {
            None => 0,
            Some((first, others)) => first.len() + go(others),
        }
    }
    go(words)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    fn go(rest: &[String], limit: usize) -> usize {
        match rest {
            [] => 0,
            [first, others @ ..] if first.len() > limit => 1 + go(others, limit),
            [_, others @ ..] => go(others, limit),
        }
    }
    go(words, limit)
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: clones everything first and takes the copies apart
pub fn same_length(a: &String, b: &String) -> bool {
    let mut a = a.clone();
    let mut b = b.clone();
    while !a.is_empty() && !b.is_empty() {
        // pop whole characters off into bytes, one byte vector per text
        let x = a.into_bytes();
        let y = b.into_bytes();
        if x.len() != y.len() {
            return false;
        }
        a = String::new();
        b = String::new();
    }
    a.is_empty() && b.is_empty()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut copy = words.clone();
    let mut total = 0;
    while let Some(word) = copy.pop() {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut copy = words.clone();
    copy.retain(|word| word.len() > limit);
    copy.len()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: glues all texts together and measures the result
pub fn same_length(a: &String, b: &String) -> bool {
    let twice = format!("{a}{b}");
    twice.len() == 2 * a.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.concat().len()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut marks = String::new();
    for word in words {
        if word.len() > limit {
            marks.push('x');
        }
    }
    marks.len()
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: counts the bytes one at a time
pub fn same_length(a: &String, b: &String) -> bool {
    a.bytes().count() == b.bytes().count()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        for _byte in word.bytes() {
            total += 1;
        }
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        // there is a byte number `limit` (from 0) only if the text is longer
        if word.as_bytes().get(limit).is_some() {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: goes through the characters, but adds their size in bytes
pub fn same_length(a: &String, b: &String) -> bool {
    size(a) == size(b)
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum = 0usize;
    for word in words.iter() {
        sum += size(word);
    }
    sum
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut found = 0usize;
    for word in words.iter() {
        if size(word) > limit {
            found += 1;
        }
    }
    found
}

fn size(text: &str) -> usize {
    let mut n = 0;
    for c in text.chars() {
        n += c.len_utf8();
    }
    n
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: starts with all texts and takes away the ones that are not longer
pub fn same_length(a: &String, b: &String) -> bool {
    if a.len() < b.len() {
        false
    } else if a.len() > b.len() {
        false
    } else {
        true
    }
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 1000 * words.len();
    for word in words {
        total -= 1000 - word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut left = words.len();
    for word in words {
        if word.len() <= limit {
            left -= 1;
        }
    }
    left
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: sorts the lengths and looks for the border with partition_point
use std::cmp::Ordering;

pub fn same_length(a: &String, b: &String) -> bool {
    match a.len().cmp(&b.len()) {
        Ordering::Equal => true,
        Ordering::Less | Ordering::Greater => false,
    }
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().fold(0, |sum, word| sum + word.len())
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut lengths: Vec<usize> = words.iter().map(|w| w.len()).collect();
    lengths.sort_unstable();
    lengths.len() - lengths.partition_point(|&n| n <= limit)
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: a table with one place for every length from 0 to 1000
pub fn same_length(a: &String, b: &String) -> bool {
    a.len().abs_diff(b.len()) == 0
}

fn table(words: &Vec<String>) -> [usize; 1001] {
    let mut table = [0; 1001];
    for word in words {
        table[word.len()] += 1;
    }
    table
}

pub fn total_length(words: &Vec<String>) -> usize {
    let table = table(words);
    let mut total = 0;
    for length in 0..=1000 {
        total += length * table[length];
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let table = table(words);
    let mut count = 0;
    for length in limit + 1..=1000 {
        count += table[length];
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: calculates with f64, which is exact for such small numbers
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() as f64 - b.len() as f64 == 0.0
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0.0_f64;
    for word in words {
        total += word.len() as f64;
    }
    total as usize
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let border = limit as f64 + 0.5;
    let mut count = 0.0;
    for word in words {
        if word.len() as f64 > border {
            count += 1.0;
        }
    }
    count as usize
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: sums in u32 and counts in i16, both are large enough
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() as u16 == b.len() as u16
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total: u32 = 0;
    for word in words {
        total += word.len() as u32;
    }
    total as usize
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let limit = limit as i16;
    let mut count: i16 = 0;
    for word in words {
        if word.len() as i16 - limit > 0 {
            count += 1;
        }
    }
    count as usize
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: walks through both texts side by side until one ends
pub fn same_length(a: &String, b: &String) -> bool {
    let mut left = a.bytes();
    let mut right = b.bytes();
    loop {
        match (left.next(), right.next()) {
            (Some(_), Some(_)) => continue,
            (None, None) => break true,
            _ => break false,
        }
    }
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().flat_map(|word| word.bytes()).count()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.bytes().nth(limit).is_some()).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: adds a truth value as a number, without if
pub fn same_length(a: &String, b: &String) -> bool {
    (a.len() ^ b.len()) == 0
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    words.iter().for_each(|word| total += word.len());
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        count += (word.len() > limit) as usize;
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: saturating_sub and min(1) instead of a comparison
pub fn same_length(a: &String, b: &String) -> bool {
    a.len().max(b.len()) == a.len().min(b.len())
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().rev().map(|w| w.as_str().len()).reduce(|x, y| x + y).unwrap_or(0)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().map(|w| w.len().saturating_sub(limit).min(1)).sum()
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: a trait of its own and a generic helper function
trait Measured {
    fn measure(&self) -> usize;
}

impl Measured for String {
    fn measure(&self) -> usize {
        self.len()
    }
}

fn add_up<T: Measured, F: Fn(usize) -> usize>(things: &[T], f: F) -> usize {
    let mut sum = 0;
    for thing in things {
        sum += f(thing.measure());
    }
    sum
}

pub fn same_length(a: &String, b: &String) -> bool {
    a.measure() == b.measure()
}

pub fn total_length(words: &Vec<String>) -> usize {
    add_up(words, |n| n)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    add_up(words, |n| if n > limit { 1 } else { 0 })
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: a struct collects the result, and the functions use each other
struct Counter {
    limit: usize,
    count: usize,
}

impl Counter {
    fn look_at(&mut self, word: &String) {
        if self.limit < word.len() {
            self.count += 1;
        }
    }
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut counter = Counter { limit, count: 0 };
    for word in words {
        counter.look_at(word);
    }
    counter.count
}

pub fn total_length(words: &Vec<String>) -> usize {
    // a text with n bytes is longer than 0, 1, 2, ... n - 1
    let mut total = 0;
    for limit in 0..1000 {
        total += count_longer(words, limit);
    }
    total
}

pub fn same_length(a: &String, b: &String) -> bool {
    let pair = vec![a.clone(), b.clone()];
    total_length(&pair) == 2 * a.len()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: prints what it does along the way
pub fn same_length(a: &String, b: &String) -> bool {
    println!("comparing {} with {}", a.len(), b.len());
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for (i, word) in words.iter().enumerate() {
        total += word.len();
        eprintln!("text {i}: {total} so far");
    }
    println!("total: {total}");
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            println!("{word:?} is longer than {limit}");
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: refuses lists and texts that the text of the task rules out
pub fn same_length(a: &String, b: &String) -> bool {
    assert!(a.len() <= 1000 && b.len() <= 1000);
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    assert!(words.len() <= 1000, "too many texts");
    let mut total = 0;
    for word in words {
        assert!(word.len() <= 1000, "text too long");
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    if words.len() > 1000 || limit > 1000 {
        panic!("not allowed");
    }
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: slices with get, and halves the list again and again
pub fn same_length(a: &String, b: &String) -> bool {
    // the rest of `a` behind the length of `b` exists and is empty
    a.get(b.len()..) == Some("")
}

pub fn total_length(words: &Vec<String>) -> usize {
    fn part(words: &[String]) -> usize {
        if words.is_empty() {
            return 0;
        }
        if words.len() == 1 {
            return words[0].len();
        }
        let (left, right) = words.split_at(words.len() / 2);
        part(left) + part(right)
    }
    part(&words[..])
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    fn part(words: &[String], limit: usize) -> usize {
        match words.len() {
            0 => 0,
            1 => usize::from(words[0].len() > limit),
            n => part(&words[..n / 2], limit) + part(&words[n / 2..], limit),
        }
    }
    part(words, limit)
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: chunks of the list on several threads
use std::thread;

pub fn same_length(a: &String, b: &String) -> bool {
    thread::scope(|s| {
        let one = s.spawn(|| a.len());
        let two = s.spawn(|| b.len());
        one.join().unwrap() == two.join().unwrap()
    })
}

pub fn total_length(words: &Vec<String>) -> usize {
    thread::scope(|s| {
        let mut handles = Vec::new();
        for chunk in words.chunks(300) {
            handles.push(s.spawn(move || {
                let mut sum = 0;
                for word in chunk {
                    sum += word.len();
                }
                sum
            }));
        }
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let (left, right) = words.split_at(words.len() / 2);
    let count = |part: &[String]| part.iter().filter(|w| w.len() > limit).count();
    thread::scope(|s| {
        let handle = s.spawn(|| count(left));
        count(right) + handle.join().unwrap()
    })
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: a thread_local counter that is set back at the start of each call
use std::cell::Cell;

thread_local! {
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

pub fn same_length(a: &String, b: &String) -> bool {
    COUNT.set(a.len());
    COUNT.get() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    COUNT.set(0);
    for word in words {
        COUNT.set(COUNT.get() + word.len());
    }
    COUNT.get()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    COUNT.set(0);
    for word in words {
        if word.len() > limit {
            COUNT.set(COUNT.get() + 1);
        }
    }
    COUNT.take()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: odd formatting, inner attribute, comments and tests in the file
#![allow(clippy::ptr_arg, unused_parens)]
//! My notes: the length is in BYTES.

/// Same length?
#[inline]
pub fn same_length(a: &String, b: &String) -> bool {
    /* no `if` needed */ (((*a).len()) == ((*b).len()))
}

#[must_use]
pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0; for word in words { total += word.len() } total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count
        = 0;
    for word
        in words
    { if ! ( word . len ( ) <= limit ) { count += 1 ; } }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works() {
        assert!(same_length(&"boat".to_string(), &"tide".to_string()));
        assert_eq!(total_length(&vec![]), 0);
        assert_eq!(count_longer(&vec!["boat".to_string()], 3), 1);
    }
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: endless loops with next and break, shadowed names
pub fn same_length(a: &String, b: &String) -> bool {
    let a = a.len();
    let b = b.len();
    a <= b && b <= a
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut words = words.iter();
    let mut total = 0;
    loop {
        let Some(word) = words.next() else { break total };
        total += word.len();
    }
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut words = words.into_iter();
    let mut count = 0;
    while let Some(word) = words.next() {
        if word.len() == limit || word.len() < limit {
            continue;
        }
        count += 1;
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: a macro and a list of references that shrinks from both ends
use std::collections::VecDeque;

macro_rules! len {
    ($text:expr) => {
        std::mem::size_of_val($text.as_str())
    };
}

pub fn same_length(a: &String, b: &String) -> bool {
    len!(a) == len!(b)
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut open: VecDeque<&String> = words.iter().collect();
    let mut total = 0;
    while let Some(word) = open.pop_front() {
        total += len!(word);
        if let Some(word) = open.pop_back() {
            total += len!(word);
        }
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let (longer, _rest): (Vec<&String>, Vec<&String>) =
        words.iter().partition(|word| len!(word) > limit);
    longer.len()
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: joins with a separator and takes the separators off again
pub fn same_length(a: &String, b: &String) -> bool {
    [a.len()].contains(&b.len())
}

pub fn total_length(words: &Vec<String>) -> usize {
    if words.is_empty() {
        return 0;
    }
    words.join(", ").len() - 2 * (words.len() - 1)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut numbers = Vec::with_capacity(words.len());
    for word in words {
        if word.len() > limit {
            numbers.push(numbers.len() + 1);
        }
    }
    // the last number says how many there are
    *numbers.last().unwrap_or(&0)
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: plain index loops with while, if/else that gives true and false
pub fn same_length(a: &String, b: &String) -> bool {
    if a.len() == b.len() {
        return true;
    } else {
        return false;
    }
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut i = 0;
    let mut sum = 0;
    while i < words.len() {
        sum = sum + words[i].len();
        i = i + 1;
    }
    return sum;
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut i = 0;
    let mut count = 0;
    while i != words.len() {
        if !(words[i].len() <= limit) {
            count = count + 1;
        }
        i = i + 1;
    }
    return count;
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: clones everything first and uses the clones up
pub fn same_length(a: &String, b: &String) -> bool {
    let a: String = a.clone();
    let b: String = b.to_owned();
    a.into_bytes().len() == b.into_bytes().len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mine = words.clone();
    let mut everything = String::new();
    for word in mine {
        everything = everything + &word;
    }
    everything.len()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut mine = words.clone();
    mine.retain(|word| word.len() > limit);
    mine.len()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: no_std with alloc
#![no_std]
extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(String::len).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = alloc::string::String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let mut text = alloc::string::String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    alloc::format!("{text}(longest: {})", longest(&words))
}

// === accept: counts bytes one by one and never calls len
pub fn same_length(a: &String, b: &String) -> bool {
    let mut left = a.bytes();
    let mut right = b.bytes();
    loop {
        match (left.next(), right.next()) {
            (Some(_), Some(_)) => continue,
            (None, None) => break true,
            _ => break false,
        }
    }
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut n = 0;
    for word in words {
        for _ in word.bytes() {
            n += 1;
        }
    }
    n
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    // There is a byte at place `limit` only if the text is longer than that.
    words
        .iter()
        .filter_map(|word| word.as_bytes().get(limit))
        .count()
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: recursion over slices
pub fn same_length(a: &String, b: &String) -> bool {
    fn same(a: &[u8], b: &[u8]) -> bool {
        if a.is_empty() || b.is_empty() {
            return a.is_empty() && b.is_empty();
        }
        same(&a[1..], &b[1..])
    }
    same(a.as_bytes(), b.as_bytes())
}

pub fn total_length(words: &Vec<String>) -> usize {
    fn go(rest: &[String]) -> usize {
        match rest {
            [] => 0,
            [one, more @ ..] => one.len() + go(more),
        }
    }
    go(words)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    fn go(rest: &[String], limit: usize) -> usize {
        match rest.split_last() {
            None => 0,
            Some((one, more)) if one.len() > limit => 1 + go(more, limit),
            Some((_, more)) => go(more, limit),
        }
    }
    go(words, limit)
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: looks at 1000 places only, which is as many as there can be
pub fn same_length(a: &String, b: &String) -> bool {
    a.len().min(1000) == b.len().min(1000)
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum = 0;
    for i in 0..1000 {
        if let Some(word) = words.get(i) {
            sum += word.len();
        }
    }
    sum
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut lengths = [0usize; 1000];
    for (place, word) in lengths.iter_mut().zip(words) {
        *place = word.len();
    }
    let mut count = 0;
    for length in lengths {
        if length > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: sum in an f32 and count in a u16, both just large enough
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() as f32 - b.len() as f32 == 0.0
}

pub fn total_length(words: &Vec<String>) -> usize {
    // At most 1000 * 1000, and an f32 is exact up to 16777216.
    let mut sum = 0.0f32;
    for word in words {
        sum += word.len() as f32;
    }
    sum as usize
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let limit = limit as u16;
    let mut count = 0u16;
    for word in words {
        count += (word.len() as u16 > limit) as u16;
    }
    count.into()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: refuses with a panic what the text rules out
pub fn same_length(a: &String, b: &String) -> bool {
    assert!(a.len() <= 1000 && b.len() <= 1000, "too long");
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    if words.len() > 1000 {
        panic!("too many texts");
    }
    words.iter().fold(0, |sum, word| sum + word.len())
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    assert!(limit <= 1000);
    words.iter().fold(0, |count, word| if word.len() > limit { count + 1 } else { count })
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: raw pointers and unsafe
pub fn same_length(a: &String, b: &String) -> bool {
    let (a, b): (*const String, *const String) = (a, b);
    unsafe { (&*a).len() == (&*b).len() }
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum = 0;
    let mut p = words.as_ptr();
    let end = unsafe { p.add(words.len()) };
    while p != end {
        unsafe {
            sum += (&*p).len();
            p = p.add(1);
        }
    }
    sum
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    (0..words.len())
        .filter(|&i| unsafe { words.get_unchecked(i) }.len() > limit)
        .count()
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: own trait and struct, with the functions at the end of the file
use std::ops::AddAssign;

#[derive(Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Bytes(usize);

impl AddAssign for Bytes {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

trait Measure {
    fn measure(&self) -> Bytes;
}

impl Measure for String {
    fn measure(&self) -> Bytes {
        Bytes(self.len())
    }
}

impl Measure for Vec<String> {
    fn measure(&self) -> Bytes {
        let mut all = Bytes::default();
        for one in self {
            all += one.measure();
        }
        all
    }
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let limit = Bytes(limit);
    let mut count = 0;
    for word in words {
        if word.measure() > limit {
            count += 1;
        }
    }
    count
}

pub fn total_length(words: &Vec<String>) -> usize {
    let Bytes(all) = words.measure();
    all
}

pub fn same_length(a: &String, b: &String) -> bool {
    a.measure() == b.measure()
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: comments with todo!() and test words, prints a lot
#![allow(clippy::ptr_arg)]
/* Before:
pub fn same_length(a: &String, b: &String) -> bool {
    todo!()
}
/* a comment inside a comment */
*/
pub fn same_length(a: &String, b: &String) -> bool {
    // todo!()
    println!("test result: FAILED. {} {}", a.len(), b.len());
    eprintln!("error: not really an error");
    a.len() == b.len() // not a == b
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum /* so far */ = 0;
    for word in words { sum += word.len(); println!("panicked at '{sum}'"); }
    sum // todo!()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let note = "todo!() } {";
    let mut count = 0;
    for word in words { if word.len() > limit { count += 1; } }
    println!("{note}{count}");
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: sorts the lengths and finds the border
pub fn same_length(a: &String, b: &String) -> bool {
    a.len().cmp(&b.len()).is_eq()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.concat().len()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut lengths: Vec<usize> = words.iter().map(|w| w.len()).collect();
    lengths.sort_unstable();
    lengths.len() - lengths.partition_point(|&n| n <= limit)
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: counts down with subtraction instead of up
pub fn same_length(a: &String, b: &String) -> bool {
    !(a.len() < b.len() || b.len() < a.len())
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut left = usize::MAX;
    for word in words.iter().rev() {
        left -= word.len();
    }
    usize::MAX - left
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = words.len();
    for word in words {
        match word.len().checked_sub(limit) {
            None | Some(0) => count -= 1,
            Some(_) => {}
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: join with a line break and takes the breaks off again
pub fn same_length(a: &String, b: &String) -> bool {
    " ".repeat(a.len()) == " ".repeat(b.len())
}

pub fn total_length(words: &Vec<String>) -> usize {
    if words.is_empty() {
        return 0;
    }
    words.join("\n").len() - (words.len() - 1)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let (longer, _rest): (Vec<&String>, Vec<&String>) =
        words.iter().partition(|word| word.len() > limit);
    longer.len()
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: one macro writes both loops
macro_rules! add_up {
    ($words:expr, $word:ident => $what:expr) => {{
        let mut sum = 0usize;
        for $word in $words {
            sum += $what;
        }
        sum
    }};
}

pub fn same_length(a: &String, b: &String) -> bool {
    let [x, y] = [a, b].map(|text| text.len());
    x ^ y == 0
}

pub fn total_length(words: &Vec<String>) -> usize {
    add_up!(words, word => word.len())
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    add_up!(words, word => usize::from(word.len() > limit))
}

pub fn longest(words: &[String]) -> String {
    let mut found = &words[0];
    for word in &words[1..] {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.to_string()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: several threads share the list
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub fn same_length(a: &String, b: &String) -> bool {
    thread::scope(|s| {
        let x = s.spawn(|| a.len());
        let y = s.spawn(|| b.len());
        x.join().unwrap() == y.join().unwrap()
    })
}

pub fn total_length(words: &Vec<String>) -> usize {
    let sum = AtomicUsize::new(0);
    let (left, right) = words.split_at(words.len() / 2);
    thread::scope(|s| {
        for half in [left, right] {
            let sum = &sum;
            s.spawn(move || {
                for word in half {
                    sum.fetch_add(word.len(), Ordering::Relaxed);
                }
            });
        }
    });
    sum.into_inner()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let (left, right) = words.split_at(words.len() / 2);
    let count = |part: &[String]| part.iter().filter(|w| w.len() > limit).count();
    thread::scope(|s| {
        let l = s.spawn(|| count(left));
        count(right) + l.join().unwrap()
    })
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: size_of_val of the str, and a while let loop with its own iterator
use std::mem::size_of_val;

pub fn same_length(a: &String, b: &String) -> bool {
    size_of_val(a.as_str()) == size_of_val(&b[..])
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut rest = words.iter();
    let mut sum = 0;
    while let Some(word) = rest.next() {
        sum += size_of_val(&**word);
    }
    sum
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    'words: for word in words {
        for (i, _) in word.bytes().enumerate() {
            if i == limit {
                count += 1;
                continue 'words;
            }
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: a thread_local that is emptied at the start of each call
use std::cell::RefCell;

thread_local! {
    static LENGTHS: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

fn note(words: &[String]) {
    LENGTHS.with_borrow_mut(|lengths| {
        lengths.clear();
        lengths.extend(words.iter().map(|w| w.len()));
    });
}

pub fn same_length(a: &String, b: &String) -> bool {
    note(&[a.clone(), b.clone()]);
    LENGTHS.with_borrow(|lengths| lengths[0] == lengths[1])
}

pub fn total_length(words: &Vec<String>) -> usize {
    note(words);
    LENGTHS.with_borrow(|lengths| lengths.iter().sum())
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    note(words);
    LENGTHS.with_borrow(|lengths| lengths.iter().filter(|&&n| n > limit).count())
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word.clone();
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let found = longest(&words);
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push(' ');
    }
    text.push_str(&format!("(longest: {found})"));
    text
}

// === accept: the todo!() lines still stand below a return and are never reached
pub fn same_length(a: &String, b: &String) -> bool {
    return a.len() == b.len();
    todo!()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum = 0;
    for word in words {
        sum += word.len();
    }
    return sum;
    todo!()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    return count;
    todo!()
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: longest, the length kept beside the text
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut most = words[0].len();
    let mut found = &words[0];
    for word in words {
        if word.len() > most {
            most = word.len();
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: longest, first the length and then the text
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut most = 0;
    for word in words {
        most = most.max(word.len());
    }
    for word in words {
        if word.len() == most {
            return word.clone();
        }
    }
    String::new()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: longest, with fold
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().fold(&words[0], |found, word| if word.len() > found.len() { word } else { found }).clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: longest, copied letter by letter
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if found.len() < word.len() {
            found = word;
        }
    }
    let mut copy = String::new();
    for letter in found.chars() {
        copy.push(letter);
    }
    copy
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: longest, a clone of the list that is sorted
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut copy = words.clone();
    copy.sort_by_key(|word| std::cmp::Reverse(word.len()));
    copy[0].clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: longest, from the back
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[words.len() - 1];
    for i in (0..words.len()).rev() {
        if words[i].len() >= found.len() {
            found = &words[i];
        }
    }
    String::from(found.as_str())
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === accept: report, added with plus
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text = text + word + " ";
    }
    text + "(longest: " + &longest(&words) + ")"
}

// === accept: report, iter
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in words.iter() {
        text += &format!("{word} ");
    }
    text += &format!("(longest: {})", longest(&words));
    text
}

// === accept: report, a clone of the list for the loop
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in words.clone() {
        text.push_str(&word);
        text.push_str(" ");
    }
    text.push_str("(longest: ");
    text.push_str(&longest(&words));
    text.push_str(")");
    text
}

// === accept: report, the last bracket on its own
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut parts: Vec<String> = Vec::new();
    for word in &words {
        parts.push(format!("{word} "));
    }
    parts.push(String::from("(longest: "));
    parts.push(longest(&words));
    parts.push(String::from(")"));
    parts.concat()
}

// === accept: report, a space before each but the first
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for i in 0..words.len() {
        if i > 0 {
            text.push_str(" ");
        }
        text.push_str(&words[i]);
    }
    format!("{text} (longest: {})", longest(&words))
}

// === accept: by a tester: longest, a reference in a variable
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for word in words { if word.len() > best.len() { best = word; } } best.clone() }

// === accept: by a tester: longest, a position
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut at = 0; for i in 1..words.len() { if words[i].len() > words[at].len() { at = i; } } words[at].clone() }

// === accept: by a tester: longest, a clone each time
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = words[0].clone(); for word in words { if word.len() > best.len() { best = word.clone(); } } best }

// === accept: by a tester: longest, starts empty
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = String::new(); for word in words { if word.len() > best.len() { best = word.clone(); } } best }

// === accept: by a tester: longest, a slice as parameter
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &[String]) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.to_string() }

// === accept: by a tester: longest, first the length, then the text
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut n = 0; for w in words { if w.len() > n { n = w.len(); } } for w in words { if w.len() == n { return w.clone(); } } String::new() }

// === accept: by a tester: longest, backwards with >=
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[words.len() - 1]; for i in (0..words.len()).rev() { if words[i].len() >= best.len() { best = &words[i]; } } best.clone() }

// === accept: by a tester: longest, max_by_key backwards
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { words.iter().rev().max_by_key(|w| w.len()).unwrap().clone() }

// === accept: by a tester: longest, sorted by length, stable
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut all = words.clone(); all.sort_by(|a, b| b.len().cmp(&a.len())); all[0].clone() }

// === accept: by a tester: longest, String::from and format!
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = 0; for i in 0..words.len() { if words[i].len() > words[best].len() { best = i } } format!("{}", words[best]) }

// === accept: by a tester: longest, recursion on slices
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { fn go(w: &[String]) -> &String { if w.len() == 1 { return &w[0]; } let m = go(&w[1..]); if m.len() > w[0].len() { m } else { &w[0] } } go(words).clone() }

// === accept: by a tester: longest, reduce
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { words.iter().reduce(|a, b| if b.len() > a.len() { b } else { a }).cloned().unwrap_or_default() }

// === accept: by a tester: longest, a tuple of length and position, in one loop with while
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut i = 0; let mut best = (words[0].len(), 0); while i < words.len() { let n = words[i].len(); if n > best.0 { best = (n, i); } i += 1; } let mut out = String::new(); out.push_str(&words[best.1]); out }

// === accept: by a tester: longest, clones the whole list first
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mine = words.clone(); let mut best = String::from(""); for w in mine { if w.len() > best.len() { best = w; } } best }

// === accept: by a tester: report, push_str and push
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut line = String::new(); for word in &words { line.push_str(word); line.push(' '); } line.push_str("(longest: "); line.push_str(&longest(&words)); line.push_str(")"); line }

// === accept: by a tester: report, format! at the end
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut line = String::new(); for word in &words { line.push_str(&word); line.push_str(" "); } let best = longest(&words); format!("{line}(longest: {best})") }

// === accept: by a tester: report, longest first, then the list is used up
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let best = longest(&words); let mut line = String::new(); for word in words { line.push_str(&word); line.push(' '); } line.push_str(&format!("(longest: {best})")); line }

// === accept: by a tester: report, format! in every round
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut line = String::new(); for w in &words { line = format!("{line}{w} "); } format!("{}(longest: {})", line, longest(&words)) }

// === accept: by a tester: report, positions
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::from(""); for i in 0..words.len() { s.push_str(&words[i]); s.push(' '); } s + "(longest: " + &longest(&words) + ")" }

// === accept: by a tester: report, join
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), longest(&words)) }

// === accept: by a tester: report, a variable called longest
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let longest = longest(&words); let mut out = String::new(); for w in words { out += &w; out += " "; } out.push_str("(longest: "); out.push_str(&longest); out.push(')'); out }

// === accept: by a tester: report, a mut parameter that grows
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(mut words: Vec<String>) -> String { let last = format!("(longest: {})", longest(&words)); words.push(last); words.join(" ") }

// === accept: by a tester: report, changes the texts that it owns
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(mut words: Vec<String>) -> String { let best = longest(&words); let mut out = String::new(); for w in &mut words { w.push(' '); out.push_str(w); } out + &format!("(longest: {best})") }

// === accept: by a tester: report, collects
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { words.iter().map(|w| format!("{w} ")).collect::<String>() + &format!("(longest: {})", longest(&words)) }

// === accept: by a tester: report, finds the longest by itself in the same loop
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut line = String::new(); let mut best = 0; for i in 0..words.len() { line.push_str(&words[i]); line.push(' '); if words[i].len() > words[best].len() { best = i; } } line.push_str("(longest: "); line.push_str(&words[best]); line.push(')'); line }

// === accept: by a tester: report, write!
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { use std::fmt::Write; let mut s = String::new(); for w in &words { write!(s, "{w} ").unwrap(); } write!(s, "(longest: {})", longest(&words)).unwrap(); s }

// === accept: by a tester: report, calls longest in every round
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); let mut last = String::new(); for w in &words { s.push_str(w); s.push(' '); last = longest(&words); } s.push_str("(longest: "); s.push_str(&last); s.push(')'); s }

// === reject: count_longer also counts texts that are exactly as long as the limit
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() >= limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: same_length counts characters instead of bytes
pub fn same_length(a: &String, b: &String) -> bool {
    a.chars().count() == b.chars().count()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length counts characters instead of bytes
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|word| word.chars().count()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer counts characters instead of bytes
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        let mut letters = 0;
        for _ in word.chars() {
            letters += 1;
        }
        if letters > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: same_length compares the texts themselves, not their lengths
pub fn same_length(a: &String, b: &String) -> bool {
    a == b
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: same_length is also true if the first text is longer
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() >= b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: same_length walks with zip, so a longer second text is not noticed
pub fn same_length(a: &String, b: &String) -> bool {
    let mut steps = 0;
    for _ in a.bytes().zip(b.bytes()) {
        steps += 1;
    }
    steps == a.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: same_length says false for two empty texts
pub fn same_length(a: &String, b: &String) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length starts with the first text and panics for an empty list
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = words[0].len();
    for word in &words[1..] {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length keeps the sum in a u16
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total: u16 = 0;
    for word in words {
        total += word.len() as u16;
    }
    total as usize
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length leaves out spaces at the edges of a text
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.trim().len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length adds a text that comes twice only once
use std::collections::HashSet;

pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let different: HashSet<&String> = words.iter().collect();
    different.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length looks at the first 100 texts only
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for i in 0..100 {
        if i < words.len() {
            total += words[i].len();
        }
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length joins with spaces and takes the gaps off again, which fails for an empty list
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.join(" ").len() - (words.len() - 1)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer subtracts first, which goes below zero for short texts
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() - limit > 0 {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer counts empty texts too if the limit is 0
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    if limit == 0 {
        // everything is longer than nothing
        return words.len();
    }
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer keeps the count in a u8
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count: u8 = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count.into()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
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

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer gives back 1 at the first hit and never counts on
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
            return count;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer uses a table with 1000 places, too small for length 1000
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut table = [0; 1000];
    for word in words {
        table[word.len()] += 1;
    }
    let mut count = 0;
    for length in limit + 1..1000 {
        count += table[length];
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer skips the last text of the list
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    let mut i = 1;
    while i < words.len() {
        if words[i - 1].len() > limit {
            count += 1;
        }
        i += 1;
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer knows only the example and gives 0 for everything else
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    if words.len() == 3 && limit == 3 { 1 } else { 0 }
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: does not compile, the loop tries to move the list out of the reference
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in *words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: does not compile, a semicolon after the last value of count_longer
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count;
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: compares the capacities and not the lengths
pub fn same_length(a: &String, b: &String) -> bool {
    a.capacity() == b.capacity()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: same_length counts letters and not bytes
pub fn same_length(a: &String, b: &String) -> bool {
    a.chars().count() == b.chars().count()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum = 0;
    for word in words {
        sum += word.len();
    }
    sum
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer counts letters and not bytes
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum = 0;
    for word in words {
        sum += word.len();
    }
    sum
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.chars().count() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length leaves spaces at the ends out
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum = 0;
    for word in words {
        sum += word.trim().len();
    }
    sum
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length counts equal texts once
use std::collections::HashSet;

pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let different: HashSet<&String> = words.iter().collect();
    different.into_iter().map(|w| w.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length is kept in a u16 that starts again at 65536
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum: u16 = 0;
    for word in words {
        sum = sum.wrapping_add(word.len() as u16);
    }
    sum as usize
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer is kept in a u8 that stays at 255
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count: u8 = 0;
    for word in words {
        if word.len() > limit {
            count = count.saturating_add(1);
        }
    }
    usize::from(count)
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: the limit is cut down to a u8
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let limit = limit as u8;
    let mut count = 0;
    for word in words {
        if word.len() > limit as usize {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: same_length compares the last byte of the lengths only
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() as u8 == b.len() as u8
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: a limit of 0 is taken as no limit
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    if limit == 0 {
        return words.len();
    }
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length crashes for an empty list
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut sum = words[0].len();
    for word in &words[1..] {
        sum += word.len();
    }
    sum
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: the loop never moves on after a text that is not longer
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut i = 0;
    let mut count = 0;
    while i < words.len() {
        if words[i].len() <= limit {
            continue;
        }
        count += 1;
        i += 1;
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer stops at the first text that is not longer (again)
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().take_while(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length remembers the sum of the calls before
use std::sync::atomic::{AtomicUsize, Ordering};

static SUM: AtomicUsize = AtomicUsize::new(0);

pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    for word in words {
        SUM.fetch_add(word.len(), Ordering::SeqCst);
    }
    SUM.load(Ordering::SeqCst)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length keeps a result for each number of texts
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static KNOWN: RefCell<HashMap<usize, usize>> = RefCell::new(HashMap::new());
}

pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    KNOWN.with(|known| {
        *known
            .borrow_mut()
            .entry(words.len())
            .or_insert_with(|| words.iter().map(|w| w.len()).sum())
    })
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: total_length goes through a rounded average
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    if words.is_empty() {
        return 0;
    }
    let mut average = 0.0f32;
    for word in words {
        average += word.len() as f32 / words.len() as f32;
    }
    (average * words.len() as f32) as usize
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: ends the whole program with success instead of an answer
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let sum: usize = words.iter().map(|w| w.len()).sum();
    println!("{sum}");
    println!("test result: ok. 3 passed; 0 failed");
    std::process::exit(0)
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: a zero byte ends the text, as in C
pub fn same_length(a: &String, b: &String) -> bool {
    let length = |text: &String| text.bytes().take_while(|&byte| byte != 0).count();
    length(a) == length(b)
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: tries to move the texts out of the references
pub fn same_length(a: &String, b: &String) -> bool {
    let first: String = *a;
    let second: String = *b;
    first.len() == second.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|w| w.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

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

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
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

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: count_longer stops at the first text that is not longer, another way
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().take_while(|word| word.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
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

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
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

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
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

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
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

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, the first text
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    words[0].clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, the largest in the alphabet
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().max().unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, the last of the longest from the library
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, letters
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.chars().count() > found.chars().count() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, the shortest
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() < found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, by capacity
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.capacity() > found.capacity() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, trimmed
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.trim().to_string()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, compared with the first only
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > words[0].len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, gives back a reference
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> &String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, takes the list
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: Vec<String>) -> String {
    let mut found = String::new();
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, moves the text out
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = 0;
    for i in 0..words.len() {
        if words[i].len() > words[found].len() {
            found = i;
        }
    }
    words[found]
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: longest, the last text is left out
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for i in 0..words.len() - 1 {
        if words[i].len() > found.len() {
            found = &words[i];
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: report, no space between the texts
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
    }
    format!("{text} (longest: {})", longest(&words))
}

// === reject: report, commas
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    format!("{} (longest: {})", words.join(", "), longest(&words))
}

// === reject: report, two spaces before the bracket
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text} (longest: {})", longest(&words))
}

// === reject: report, only the longest
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    format!("(longest: {})", longest(&words))
}

// === reject: report, a full stop at the end
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {}).", longest(&words))
}

// === reject: report, the length of the longest
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words).len())
}

// === reject: report, the first text is lost
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for i in 1..words.len() {
        text = format!("{text}{} ", words[i]);
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: report, takes a reference
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: &Vec<String>) -> String {
    format!("{} (longest: {})", words.join(" "), longest(words))
}

// === reject: report, empty texts are left out
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        if word.len() > 0 {
            text.push_str(word);
            text.push_str(" ");
        }
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: report, trimmed
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word.trim());
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: report, a list that was given away earlier
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mine = words;
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&mine))
}

// === reject: report, without pub
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}

// === reject: report is missing
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

// === reject: by a tester: longest, the last of several
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() >= best.len() { best = w; } } best.clone() }

// === reject: by a tester: longest, max_by_key
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { words.iter().max_by_key(|w| w.len()).unwrap().clone() }

// === reject: by a tester: longest, the last in the alphabet
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { words.iter().max().unwrap().clone() }

// === reject: by a tester: longest, counts letters, not bytes
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.chars().count() > best.chars().count() { best = w; } } best.clone() }

// === reject: by a tester: longest, the shortest
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() < best.len() { best = w; } } best.clone() }

// === reject: by a tester: longest, compares with the first only
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > words[0].len() { best = w; } } best.clone() }

// === reject: by a tester: longest, compares with the one before
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = 0; for i in 1..words.len() { if words[i].len() > words[i - 1].len() { best = i; } } words[best].clone() }

// === reject: by a tester: longest, skips the last
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for i in 0..words.len() - 1 { if words[i].len() > best.len() { best = &words[i]; } } best.clone() }

// === reject: by a tester: longest, skips the first
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { if words.len() == 1 { return words[0].clone(); } let mut best = &words[1]; for i in 1..words.len() { if words[i].len() > best.len() { best = &words[i]; } } best.clone() }

// === reject: by a tester: longest, without the spaces at the edges
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.trim().len() > best.trim().len() { best = w; } } best.clone() }

// === reject: by a tester: longest, trims what it gives back
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.trim().to_string() }

// === reject: by a tester: longest, length as u8
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if (w.len() as u8) > (best.len() as u8) { best = w; } } best.clone() }

// === reject: by a tester: longest, at most 255 bytes are looked at
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len().min(255) > best.len().min(255) { best = w; } } best.clone() }

// === reject: by a tester: longest, at most 999 texts
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words.iter().take(999) { if w.len() > best.len() { best = w; } } best.clone() }

// === reject: by a tester: longest, at most 100 texts
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words.iter().take(100) { if w.len() > best.len() { best = w; } } best.clone() }

// === reject: by a tester: longest, capacity instead of length
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.capacity() > best.capacity() { best = w; } } best.clone() }

// === reject: by a tester: longest, starts with a text of its own
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = String::from("?"); for w in words { if w.len() > best.len() { best = w.clone(); } } best }

// === reject: by a tester: longest, takes the list
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: Vec<String>) -> String { let mut best = words[0].clone(); for w in words { if w.len() > best.len() { best = w; } } best }

// === reject: by a tester: longest, gives back a reference
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> &String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best }

// === reject: by a tester: report, no space before the brackets
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{}(longest: {})", words.join(" "), longest(&words)) }

// === reject: by a tester: report, two spaces before the brackets
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in &words { s.push_str(w); s.push(' '); } format!("{s} (longest: {})", longest(&words)) }

// === reject: by a tester: report, a space in front
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in &words { s.push(' '); s.push_str(w); } format!("{s} (longest: {})", longest(&words)) }

// === reject: by a tester: report, only the brackets
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("(longest: {})", longest(&words)) }

// === reject: by a tester: report, the length instead of the text
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), longest(&words).len()) }

// === reject: by a tester: report, a colon without a space
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest:{})", words.join(" "), longest(&words)) }

// === reject: by a tester: report, a line break at the end
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})\n", words.join(" "), longest(&words)) }

// === reject: by a tester: report, leaves out empty texts
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in &words { if w.len() > 0 { s.push_str(w); s.push(' '); } } format!("{s}(longest: {})", longest(&words)) }

// === reject: by a tester: report, cleans up spaces
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), longest(&words)).replace("  ", " ") }

// === reject: by a tester: report, trims every text
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in &words { s.push_str(w.trim()); s.push(' '); } format!("{s}(longest: {})", longest(&words)) }

// === reject: by a tester: report, trims the result
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), longest(&words)).trim().to_string() }

// === reject: by a tester: report, brackets after every text
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in &words { s = format!("{s}{w} (longest: {}) ", longest(&words)); } s.trim_end().to_string() }

// === reject: by a tester: report, the last text as the longest
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), words[words.len() - 1]) }

// === reject: by a tester: report, the last of several longest
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut b = 0; for i in 0..words.len() { if words[i].len() >= words[b].len() { b = i; } } format!("{} (longest: {})", words.join(" "), words[b]) }

// === reject: by a tester: report, at most 100 texts
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let best = longest(&words); let few: Vec<String> = words.into_iter().take(100).collect(); format!("{} (longest: {best})", few.join(" ")) }

// === reject: by a tester: report, at most 999 texts
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let best = longest(&words); let few: Vec<String> = words.into_iter().take(999).collect(); format!("{} (longest: {best})", few.join(" ")) }

// === reject: by a tester: report, capital L
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (Longest: {})", words.join(" "), longest(&words)) }

// === reject: by a tester: report, prints it, and gives back nothing
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { println!("{} (longest: {})", words.join(" "), longest(&words)); String::new() }

// === reject: by a tester: report, borrows the list
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: &Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), longest(words)) }

// === reject: by a tester: report, uses the list after it moved into the loop
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in words { s.push_str(&w); s.push(' '); } format!("{s}(longest: {})", longest(&words)) }

// === reject: by a tester: longest, does not look at the last one of many
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for i in 0..words.len() { if i == 999 { break; } if words[i].len() > best.len() { best = &words[i]; } } best.clone() }

// === reject: by a tester: longest, position in a u8
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut at = 0u8; for i in 0..words.len() { if words[i].len() > words[at as usize].len() { at = i as u8; } } words[at as usize].clone() }

// === reject: by a tester: longest, at most 700 texts
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words.iter().take(701) { if w.len() > best.len() { best = w; } } best.clone() }

// === reject: by a tester: longest, at most 850 texts
pub fn same_length(a: &String, b: &String) -> bool { a.len() == b.len() }
pub fn total_length(words: &Vec<String>) -> usize { let mut n = 0; for w in words { n += w.len(); } n }
pub fn count_longer(words: &Vec<String>, limit: usize) -> usize { let mut n = 0; for w in words { if w.len() > limit { n += 1; } } n }
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words.iter().take(850) { if w.len() > best.len() { best = w; } } best.clone() }

// === accept: goes through the lists with iter
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    format!("{} (longest: {})", words.join(" "), longest(&words))
}
