// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: with return and if else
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

// === accept: sorts the lengths and looks for the border with partition_point
use std::cmp::Ordering;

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

// === accept: a trait of its own and a generic helper function
trait Measured {
    fn measure(&self) -> usize;
}

impl Measured for String {
    fn measure(&self) -> usize {
        self.len()
    }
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

// === accept: chunks of the list on several threads
use std::thread;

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

// === accept: a macro and a list of references that shrinks from both ends
use std::collections::VecDeque;

macro_rules! len {
    ($text:expr) => {
        std::mem::size_of_val($text.as_str())
    };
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

// === accept: no_std with alloc
#![no_std]
extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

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
/* a comment inside a comment */
*/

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

// === accept: longest, the length kept beside the text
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
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for word in words { if word.len() > best.len() { best = word; } } best.clone() }

// === accept: by a tester: longest, a position
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut at = 0; for i in 1..words.len() { if words[i].len() > words[at].len() { at = i; } } words[at].clone() }

// === accept: by a tester: longest, a clone each time
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = words[0].clone(); for word in words { if word.len() > best.len() { best = word.clone(); } } best }

// === accept: by a tester: longest, starts empty
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = String::new(); for word in words { if word.len() > best.len() { best = word.clone(); } } best }

// === accept: by a tester: longest, a slice as parameter
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &[String]) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.to_string() }

// === accept: by a tester: longest, first the length, then the text
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut n = 0; for w in words { if w.len() > n { n = w.len(); } } for w in words { if w.len() == n { return w.clone(); } } String::new() }

// === accept: by a tester: longest, backwards with >=
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[words.len() - 1]; for i in (0..words.len()).rev() { if words[i].len() >= best.len() { best = &words[i]; } } best.clone() }

// === accept: by a tester: longest, max_by_key backwards
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { words.iter().rev().max_by_key(|w| w.len()).unwrap().clone() }

// === accept: by a tester: longest, sorted by length, stable
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut all = words.clone(); all.sort_by(|a, b| b.len().cmp(&a.len())); all[0].clone() }

// === accept: by a tester: longest, String::from and format!
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = 0; for i in 0..words.len() { if words[i].len() > words[best].len() { best = i } } format!("{}", words[best]) }

// === accept: by a tester: longest, recursion on slices
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { fn go(w: &[String]) -> &String { if w.len() == 1 { return &w[0]; } let m = go(&w[1..]); if m.len() > w[0].len() { m } else { &w[0] } } go(words).clone() }

// === accept: by a tester: longest, reduce
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { words.iter().reduce(|a, b| if b.len() > a.len() { b } else { a }).cloned().unwrap_or_default() }

// === accept: by a tester: longest, a tuple of length and position, in one loop with while
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut i = 0; let mut best = (words[0].len(), 0); while i < words.len() { let n = words[i].len(); if n > best.0 { best = (n, i); } i += 1; } let mut out = String::new(); out.push_str(&words[best.1]); out }

// === accept: by a tester: longest, clones the whole list first
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mine = words.clone(); let mut best = String::from(""); for w in mine { if w.len() > best.len() { best = w; } } best }

// === accept: by a tester: report, push_str and push
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut line = String::new(); for word in &words { line.push_str(word); line.push(' '); } line.push_str("(longest: "); line.push_str(&longest(&words)); line.push_str(")"); line }

// === accept: by a tester: report, format! at the end
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut line = String::new(); for word in &words { line.push_str(&word); line.push_str(" "); } let best = longest(&words); format!("{line}(longest: {best})") }

// === accept: by a tester: report, longest first, then the list is used up
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let best = longest(&words); let mut line = String::new(); for word in words { line.push_str(&word); line.push(' '); } line.push_str(&format!("(longest: {best})")); line }

// === accept: by a tester: report, format! in every round
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut line = String::new(); for w in &words { line = format!("{line}{w} "); } format!("{}(longest: {})", line, longest(&words)) }

// === accept: by a tester: report, positions
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::from(""); for i in 0..words.len() { s.push_str(&words[i]); s.push(' '); } s + "(longest: " + &longest(&words) + ")" }

// === accept: by a tester: report, join
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), longest(&words)) }

// === accept: by a tester: report, a variable called longest
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let longest = longest(&words); let mut out = String::new(); for w in words { out += &w; out += " "; } out.push_str("(longest: "); out.push_str(&longest); out.push(')'); out }

// === accept: by a tester: report, a mut parameter that grows
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(mut words: Vec<String>) -> String { let last = format!("(longest: {})", longest(&words)); words.push(last); words.join(" ") }

// === accept: by a tester: report, changes the texts that it owns
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(mut words: Vec<String>) -> String { let best = longest(&words); let mut out = String::new(); for w in &mut words { w.push(' '); out.push_str(w); } out + &format!("(longest: {best})") }

// === accept: by a tester: report, collects
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { words.iter().map(|w| format!("{w} ")).collect::<String>() + &format!("(longest: {})", longest(&words)) }

// === accept: by a tester: report, finds the longest by itself in the same loop
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut line = String::new(); let mut best = 0; for i in 0..words.len() { line.push_str(&words[i]); line.push(' '); if words[i].len() > words[best].len() { best = i; } } line.push_str("(longest: "); line.push_str(&words[best]); line.push(')'); line }

// === accept: by a tester: report, write!
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { use std::fmt::Write; let mut s = String::new(); for w in &words { write!(s, "{w} ").unwrap(); } write!(s, "(longest: {})", longest(&words)).unwrap(); s }

// === accept: by a tester: report, calls longest in every round
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); let mut last = String::new(); for w in &words { s.push_str(w); s.push(' '); last = longest(&words); } s.push_str("(longest: "); s.push_str(&last); s.push(')'); s }

// === reject: total_length counts equal texts once
use std::collections::HashSet;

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

// === reject: report, only the longest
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
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() >= best.len() { best = w; } } best.clone() }

// === reject: by a tester: longest, max_by_key
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { words.iter().max_by_key(|w| w.len()).unwrap().clone() }

// === reject: by a tester: longest, the last in the alphabet
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { words.iter().max().unwrap().clone() }

// === reject: by a tester: longest, counts letters, not bytes
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.chars().count() > best.chars().count() { best = w; } } best.clone() }

// === reject: by a tester: longest, the shortest
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() < best.len() { best = w; } } best.clone() }

// === reject: by a tester: longest, compares with the first only
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > words[0].len() { best = w; } } best.clone() }

// === reject: by a tester: longest, compares with the one before
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = 0; for i in 1..words.len() { if words[i].len() > words[i - 1].len() { best = i; } } words[best].clone() }

// === reject: by a tester: longest, skips the last
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for i in 0..words.len() - 1 { if words[i].len() > best.len() { best = &words[i]; } } best.clone() }

// === reject: by a tester: longest, skips the first
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { if words.len() == 1 { return words[0].clone(); } let mut best = &words[1]; for i in 1..words.len() { if words[i].len() > best.len() { best = &words[i]; } } best.clone() }

// === reject: by a tester: longest, without the spaces at the edges
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.trim().len() > best.trim().len() { best = w; } } best.clone() }

// === reject: by a tester: longest, trims what it gives back
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.trim().to_string() }

// === reject: by a tester: longest, length as u8
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if (w.len() as u8) > (best.len() as u8) { best = w; } } best.clone() }

// === reject: by a tester: longest, at most 255 bytes are looked at
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len().min(255) > best.len().min(255) { best = w; } } best.clone() }

// === reject: by a tester: longest, at most 999 texts
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words.iter().take(999) { if w.len() > best.len() { best = w; } } best.clone() }

// === reject: by a tester: longest, at most 100 texts
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words.iter().take(100) { if w.len() > best.len() { best = w; } } best.clone() }

// === reject: by a tester: longest, capacity instead of length
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.capacity() > best.capacity() { best = w; } } best.clone() }

// === reject: by a tester: longest, starts with a text of its own
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = String::from("?"); for w in words { if w.len() > best.len() { best = w.clone(); } } best }

// === reject: by a tester: longest, takes the list
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: Vec<String>) -> String { let mut best = words[0].clone(); for w in words { if w.len() > best.len() { best = w; } } best }

// === reject: by a tester: longest, gives back a reference
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> &String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best }

// === reject: by a tester: report, two spaces before the brackets
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in &words { s.push_str(w); s.push(' '); } format!("{s} (longest: {})", longest(&words)) }

// === reject: by a tester: report, a space in front
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in &words { s.push(' '); s.push_str(w); } format!("{s} (longest: {})", longest(&words)) }

// === reject: by a tester: report, only the brackets
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("(longest: {})", longest(&words)) }

// === reject: by a tester: report, the length instead of the text
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), longest(&words).len()) }

// === reject: by a tester: report, a line break at the end
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})\n", words.join(" "), longest(&words)) }

// === reject: by a tester: report, leaves out empty texts
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in &words { if w.len() > 0 { s.push_str(w); s.push(' '); } } format!("{s}(longest: {})", longest(&words)) }

// === reject: by a tester: report, cleans up spaces
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), longest(&words)).replace("  ", " ") }

// === reject: by a tester: report, trims every text
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in &words { s.push_str(w.trim()); s.push(' '); } format!("{s}(longest: {})", longest(&words)) }

// === reject: by a tester: report, trims the result
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), longest(&words)).trim().to_string() }

// === reject: by a tester: report, brackets after every text
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in &words { s = format!("{s}{w} (longest: {}) ", longest(&words)); } s.trim_end().to_string() }

// === reject: by a tester: report, the last text as the longest
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), words[words.len() - 1]) }

// === reject: by a tester: report, the last of several longest
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut b = 0; for i in 0..words.len() { if words[i].len() >= words[b].len() { b = i; } } format!("{} (longest: {})", words.join(" "), words[b]) }

// === reject: by a tester: report, at most 100 texts
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let best = longest(&words); let few: Vec<String> = words.into_iter().take(100).collect(); format!("{} (longest: {best})", few.join(" ")) }

// === reject: by a tester: report, at most 999 texts
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let best = longest(&words); let few: Vec<String> = words.into_iter().take(999).collect(); format!("{} (longest: {best})", few.join(" ")) }

// === reject: by a tester: report, capital L
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { format!("{} (Longest: {})", words.join(" "), longest(&words)) }

// === reject: by a tester: report, prints it, and gives back nothing
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { println!("{} (longest: {})", words.join(" "), longest(&words)); String::new() }

// === reject: by a tester: report, borrows the list
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: &Vec<String>) -> String { format!("{} (longest: {})", words.join(" "), longest(words)) }

// === reject: by a tester: report, uses the list after it moved into the loop
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words { if w.len() > best.len() { best = w; } } best.clone() }
pub fn report(words: Vec<String>) -> String { let mut s = String::new(); for w in words { s.push_str(&w); s.push(' '); } format!("{s}(longest: {})", longest(&words)) }

// === reject: by a tester: longest, does not look at the last one of many
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for i in 0..words.len() { if i == 999 { break; } if words[i].len() > best.len() { best = &words[i]; } } best.clone() }

// === reject: by a tester: longest, position in a u8
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut at = 0u8; for i in 0..words.len() { if words[i].len() > words[at as usize].len() { at = i as u8; } } words[at as usize].clone() }

// === reject: by a tester: longest, at most 700 texts
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words.iter().take(701) { if w.len() > best.len() { best = w; } } best.clone() }

// === reject: by a tester: longest, at most 850 texts
pub fn report(words: Vec<String>) -> String { let mut out = String::new(); for w in &words { out.push_str(w); out.push(' '); } let best = longest(&words); out.push_str("(longest: "); out.push_str(&best); out.push(')'); out }
pub fn longest(words: &Vec<String>) -> String { let mut best = &words[0]; for w in words.iter().take(850) { if w.len() > best.len() { best = w; } } best.clone() }

// === accept: goes through the lists with iter
pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    format!("{} (longest: {})", words.join(" "), longest(&words))
}

// === accept: an earlier solution, solution-positions.rs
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
    for i in 0..words.len() {
        text = format!("{text}{} ", words[i]);
    }
    let found = longest(&words);
    format!("{text}(longest: {found})")
}
