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
