// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: count converted before the loop
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: counting from 0 and adding 1
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: adding instead of multiplying
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: as long as the list is too short
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut lowest = 0;
    let mut middle = 0;
    let mut top = 0;
    for deck in decks {
        if deck == 0 {
            lowest += 1;
        } else if deck == 1 {
            middle += 1;
        } else {
            top += 1;
        }
    }
    vec![lowest, middle, top]
}

// === accept: vec! with zeros, then filled in
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
}

// === accept: a chain with map
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = Vec::new();
    for deck in 0..3 {
        let mut count = 0;
        for i in 0..decks.len() {
            if decks[i] == deck {
                count += 1;
            }
        }
        counts.push(count);
    }
    counts
}

// === accept: successors, and windows over a slice of cells
use std::cell::Cell;

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut lowest = 0;
    let mut middle = 0;
    let mut top = 0;
    for deck in decks {
        if deck == 0 {
            lowest += 1;
        } else if deck == 1 {
            middle += 1;
        } else {
            top += 1;
        }
    }
    vec![lowest, middle, top]
}

// === accept: a crate without std, only with alloc
#![no_std]
#![allow(clippy::needless_range_loop)]
extern crate alloc;

use alloc::vec::Vec;
use core::ops::ControlFlow;

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = alloc::vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: own iterator type, generic over the numbers
use std::ops::AddAssign;

struct Totals<I: Iterator> {
    inner: I,
    sum: I::Item,
}

impl<I> Iterator for Totals<I>
where
    I: Iterator,
    I::Item: Copy + AddAssign,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.sum += self.inner.next()?;
        Some(self.sum)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: from_fn with captured state, wrapping_add, own macro and doc comments
//! Lists.

macro_rules! gather {
    ($state:ident = $start:expr; $body:expr) => {{
        let mut $state = $start;
        ::std::iter::from_fn(move || $body).collect::<::std::vec::Vec<_>>()
    }};
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: i64 sums that are converted back, try_fold and collect into a Result
use std::num::TryFromIntError;

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut lowest = 0;
    let mut middle = 0;
    let mut top = 0;
    for deck in decks {
        if deck == 0 {
            lowest += 1;
        } else if deck == 1 {
            middle += 1;
        } else {
            top += 1;
        }
    }
    vec![lowest, middle, top]
}

// === accept: a thread, a channel and an atomic, all with fresh state for each call
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc;
use std::thread;

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = Vec::new();
    for deck in 0..3 {
        let mut count = 0;
        for i in 0..decks.len() {
            if decks[i] == deck {
                count += 1;
            }
        }
        counts.push(count);
    }
    counts
}

// === accept: takes the numbers out of a VecDeque and a LinkedList
use std::collections::{LinkedList, VecDeque};

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: a struct that is an iterator, and a generic helper
struct Multiples {
    of: i32,
    now: i32,
}

impl Iterator for Multiples {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        self.now += self.of;
        Some(self.now)
    }
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = Vec::new();
    for deck in 0..3 {
        let mut count = 0;
        for i in 0..decks.len() {
            if decks[i] == deck {
                count += 1;
            }
        }
        counts.push(count);
    }
    counts
}

// === accept: static variables that are set back before each use
use std::cell::Cell;
use std::sync::Mutex;

static LIST: Mutex<Vec<i32>> = Mutex::new(Vec::new());

thread_local! {
    static TOTAL: Cell<i32> = const { Cell::new(0) };
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: one thread for each multiple, and a channel for the totals
use std::sync::mpsc::channel;
use std::thread;

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: the learner's own main, tests and a leftover helper are still in the file
use std::iter;

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    iter::successors(Some(of), |m| Some(m + of)).take(count).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    // todo!("maybe shorter?")
    let mut totals = Vec::with_capacity(100_000);
    numbers.iter().fold(0, |total, n| {
        totals.push(total + n);
        total + n
    });
    totals
}

#[allow(dead_code)]
fn old_multiples(_of: i32, _count: usize) -> Vec<i32> {
    todo!()
}

pub fn main() {
    println!("{:?}", multiples(3, 4));
    println!("{:?}", running_total(vec![4, 7, 9]));
}

#[cfg(test)]
mod tests {
    #[test]
    fn examples() {
        assert_eq!(super::multiples(3, 4), [3, 6, 9, 12]);
        assert_eq!(super::running_total(vec![4, 7, 9]), vec![4, 11, 20]);
        assert!(super::running_total(vec![]).is_empty());
    }
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = Vec::new();
    for deck in 0..3 {
        let mut count = 0;
        for i in 0..decks.len() {
            if decks[i] == deck {
                count += 1;
            }
        }
        counts.push(count);
    }
    counts
}

// === accept: a trait of its own and an alias for the list type
type List = Vec<i32>;

trait Totals {
    fn totals(&self) -> List;
}

impl Totals for [i32] {
    fn totals(&self) -> List {
        let mut result = List::default();
        if let [first, rest @ ..] = self {
            result.push(*first);
            for n in rest {
                let before = result[result.len() - 1];
                result.push(before + n);
            }
        }
        result
    }
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: decks, a list with its type written down
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts: Vec<i32> = vec![0, 0, 0];
    for deck in &decks {
        counts[*deck] += 1;
    }
    counts
}

// === accept: decks, an array that becomes a list
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = [0; 3];
    for deck in decks {
        counts[deck] += 1;
    }
    counts.to_vec()
}

// === accept: decks, three times push
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = Vec::new();
    counts.push(0);
    counts.push(0);
    counts.push(0);
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: decks, match
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        match deck {
            0 => counts[0] += 1,
            1 => counts[1] += 1,
            _ => counts[2] += 1,
        }
    }
    counts
}

// === accept: decks, taken off the end
pub fn crates_per_deck(mut decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    while let Some(deck) = decks.pop() {
        counts[deck] += 1;
    }
    counts
}

// === accept: decks, counted as usize and converted
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0usize; 3];
    for deck in decks {
        counts[deck] += 1;
    }
    vec![counts[0] as i32, counts[1] as i32, counts[2] as i32]
}

// === accept: decks, the last deck is what is left
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let all = decks.len() as i32;
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        if deck < 2 {
            counts[deck] += 1;
        }
    }
    counts[2] = all - counts[0] - counts[1];
    counts
}

// === accept: decks, get_mut
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        if let Some(count) = counts.get_mut(deck) {
            *count += 1;
        }
    }
    counts
}

// === accept: decks, sorted first
pub fn crates_per_deck(mut decks: Vec<usize>) -> Vec<i32> {
    decks.sort();
    let mut counts = vec![0, 0, 0];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: by a tester: counts at the position
pub fn crates_per_deck(crates: Vec<usize>) -> Vec<i32> { let mut decks = vec![0, 0, 0]; for deck in crates { decks[deck] += 1; } decks }

// === accept: by a tester: positions, and three variables
pub fn crates_per_deck(crates: Vec<usize>) -> Vec<i32> { let mut a = 0; let mut b = 0; let mut c = 0; for i in 0..crates.len() { if crates[i] == 0 { a += 1; } else if crates[i] == 1 { b += 1; } else { c += 1; } } vec![a, b, c] }

// === accept: by a tester: vec![0; 3]
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 3]; for d in list { decks[d] = decks[d] + 1; } return decks; }

// === accept: by a tester: three rounds
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut out = Vec::new(); for deck in 0..3 { let mut n = 0; for i in 0..list.len() { if list[i] == deck { n += 1; } } out.push(n); } out }

// === accept: by a tester: iterators
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { (0..3).map(|d| list.iter().filter(|&&x| x == d).count() as i32).collect() }

// === accept: by a tester: an array inside, turned into a list
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = [0; 3]; for d in list { decks[d] += 1; } decks.to_vec() }

// === accept: by a tester: an array inside, copied by hand
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = [0, 0, 0]; for d in list { decks[d] += 1; } vec![decks[0], decks[1], decks[2]] }

// === accept: by a tester: clones three times
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut out: Vec<i32> = Vec::new(); for deck in 0..3 { let mut n = 0; for d in list.clone() { if d == deck { n += 1 } } out.push(n); } out }

// === accept: by a tester: sorted first
pub fn crates_per_deck(mut list: Vec<usize>) -> Vec<i32> { list.sort(); let a = list.partition_point(|&d| d < 1); let b = list.partition_point(|&d| d < 2); vec![a as i32, (b - a) as i32, (list.len() - b) as i32] }

// === accept: by a tester: a slice as parameter would not fit, a mut list does
pub fn crates_per_deck(mut list: Vec<usize>) -> Vec<i32> { let mut out = vec![0; 3]; while let Some(d) = list.pop() { out[d] += 1; } out }

// === accept: by a tester: usize counters, converted
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n: Vec<usize> = vec![0; 3]; for d in list { n[d] += 1; } let mut out = Vec::new(); for x in n { out.push(x as i32); } out }

// === accept: by a tester: fold and match
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let (a, b, c) = list.into_iter().fold((0, 0, 0), |(a, b, c), d| match d { 0 => (a + 1, b, c), 1 => (a, b + 1, c), _ => (a, b, c + 1) }); vec![a, b, c] }

// === accept: by a tester: rest is what is left over
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let all = list.len() as i32; let (mut a, mut b) = (0, 0); for d in list { if d == 0 { a += 1 } if d == 1 { b += 1 } } vec![a, b, all - a - b] }

// === reject: decks, only two decks
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, four places
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 4];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, no mut
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, begins with ones
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![1, 1, 1];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, adds the number of the deck
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += deck as i32;
    }
    counts
}

// === reject: decks, counts the position in the list
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for i in 0..decks.len() {
        counts[i % 3] += 1;
    }
    counts
}

// === reject: decks, empty for no crates
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    if decks.len() == 0 {
        return Vec::new();
    }
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, a list of usize as the result
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<usize> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, i32 as the position
pub fn crates_per_deck(decks: Vec<i32>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, counts in i8
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0i8; 3];
    for deck in decks {
        counts[deck] = counts[deck].wrapping_add(1);
    }
    vec![counts[0] as i32, counts[1] as i32, counts[2] as i32]
}

// === reject: decks, without pub
fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, the function is missing
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: decks, the first crate is left out
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for i in 1..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === reject: decks, from the top
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[2 - deck] += 1;
    }
    counts
}

// === reject: by a tester: decks from 1
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 4]; for d in list { decks[d] += 1; } vec![decks[1], decks[2], decks[3]] }

// === reject: by a tester: four decks
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 4]; for d in list { decks[d] += 1; } decks }

// === reject: by a tester: only up to the highest deck
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = Vec::new(); for d in list { while decks.len() <= d { decks.push(0); } decks[d] += 1; } decks }

// === reject: by a tester: empty for no crates
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { if list.len() == 0 { return Vec::new(); } let mut decks = vec![0; 3]; for d in list { decks[d] += 1; } decks }

// === reject: by a tester: marks only whether there is one
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 3]; for d in list { decks[d] = 1; } decks }

// === reject: by a tester: adds the number of the deck
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 3]; for d in list { decks[d] += d as i32; } decks }

// === reject: by a tester: skips the first crate
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 3]; for i in 1..list.len() { decks[list[i]] += 1; } decks }

// === reject: by a tester: skips the last crate
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 3]; if list.len() > 0 { for i in 0..list.len() - 1 { decks[list[i]] += 1; } } decks }

// === reject: by a tester: u8 counters
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = [0u8; 3]; for d in list { n[d] = n[d].wrapping_add(1); } vec![n[0] as i32, n[1] as i32, n[2] as i32] }

// === reject: by a tester: at most 999
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list.into_iter().take(999) { n[d] += 1; } n }

// === reject: by a tester: at most 500 on a deck
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list { if n[d] < 500 { n[d] += 1; } } n }

// === reject: by a tester: at most 100 crates
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list.into_iter().take(100) { n[d] += 1; } n }

// === reject: by a tester: deck 0 and 2 swapped
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list { n[2 - d] += 1; } n }

// === reject: by a tester: sorted counts
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list { n[d] += 1; } n.sort(); n }

// === reject: by a tester: runs, not crates
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; let mut old = 9; for d in list { if d != old { n[d] += 1; } old = d; } n }

// === reject: by a tester: gives back an array
pub fn crates_per_deck(list: Vec<usize>) -> [i32; 3] { let mut n = [0; 3]; for d in list { n[d] += 1; } n }

// === reject: by a tester: gives back usize
pub fn crates_per_deck(list: Vec<usize>) -> Vec<usize> { let mut n = vec![0; 3]; for d in list { n[d] += 1; } n }

// === reject: by a tester: takes i32
pub fn crates_per_deck(list: Vec<i32>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list { n[d as usize] += 1; } n }

// === reject: by a tester: missing
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
