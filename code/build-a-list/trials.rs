// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: count converted before the loop
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count as i32 {
        list.push(of * i);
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: counting from 0 and adding 1
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 0..count {
        list.push((i as i32 + 1) * of);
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: adding instead of multiplying
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut value = 0;
    for _ in 0..count {
        value += of;
        list.push(value);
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: as long as the list is too short
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list: Vec<i32> = Vec::new();
    while list.len() < count {
        list.push(of * (list.len() as i32 + 1));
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
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![0; count];
    for i in 0..count {
        list[i] = of * (i as i32 + 1);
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
}

// === accept: a chain with map
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (1..=count as i32).map(|i| i * of).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut sum = 0;
    numbers.into_iter().map(|n| { sum += n; sum }).collect()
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

// === accept: a range with steps
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (of..).step_by(of as usize).take(count).collect()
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: return with a semicolon
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    return list;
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: positions instead of values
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
    for i in 0..numbers.len() {
        sum += numbers[i];
        totals.push(sum);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: the last total plus the next number
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals: Vec<i32> = Vec::new();
    for i in 0..numbers.len() {
        if i == 0 {
            totals.push(numbers[0]);
        } else {
            totals.push(totals[i - 1] + numbers[i]);
        }
    }
    totals
}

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

// === accept: a sum from the start for each position
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for end in 1..=numbers.len() {
        let mut sum = 0;
        for i in 0..end {
            sum += numbers[i];
        }
        totals.push(sum);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
}

// === accept: changed in place through a new name
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = numbers;
    for i in 1..totals.len() {
        totals[i] = totals[i - 1] + totals[i];
    }
    totals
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

// === accept: borrowing in the loop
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
    for number in &numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: the empty list as a case of its own
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    if count == 0 {
        return vec![];
    }
    let mut list = vec![of];
    for i in 1..count {
        list.push(list[i - 1] + of);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    if numbers.len() == 0 {
        return numbers;
    }
    let mut totals = vec![numbers[0]];
    for i in 1..numbers.len() {
        totals.push(totals[i - 1] + numbers[i]);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: plain loops with push, the counter cast with as
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut result = Vec::new();
    for i in 1..=count {
        result.push(of * i as i32);
    }
    return result;
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut result = Vec::new();
    let mut total = 0;
    for number in numbers {
        total += number;
        result.push(total);
    }
    return result;
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: map and scan
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (1..=count as i32).map(|k| k * of).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    numbers
        .into_iter()
        .scan(0, |sum, n| {
            *sum += n;
            Some(*sum)
        })
        .collect()
}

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

// === accept: no multiplication, adds the number again and again; while with an index
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list: Vec<i32> = vec![];
    let mut current = 0;
    let mut i = 0;
    while i < count {
        current = current + of;
        list.push(current);
        i = i + 1;
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut list: Vec<i32> = vec![];
    let mut sum = 0;
    let mut i = 0;
    while i < numbers.len() {
        sum = sum + numbers[i];
        list.push(sum);
        i = i + 1;
    }
    list
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
}

// === accept: step_by on an open range, and the given list changed in place
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (of..).step_by(of as usize).take(count).collect()
}

pub fn running_total(mut numbers: Vec<i32>) -> Vec<i32> {
    numbers.iter_mut().fold(0, |sum, n| {
        *n += sum;
        *n
    });
    numbers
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

// === accept: list of zeros filled by index, and the one before is read from the result
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut result = vec![0; count];
    for i in 0..count {
        let factor: i32 = (i + 1).try_into().unwrap();
        result[i] = factor * of;
    }
    result
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut result = numbers.clone();
    for i in 0..result.len() {
        if i > 0 {
            result[i] = result[i - 1] + numbers[i];
        }
    }
    result
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: multiples is only the running total of equal numbers
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    running_total(vec![of; count])
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut sums = Vec::with_capacity(numbers.len());
    for &n in &numbers {
        sums.push(n + sums.last().copied().unwrap_or_default());
    }
    sums
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: tries every number up to the last multiple; adds each list again from the start
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut found = Vec::new();
    let last = of * (count as i32);
    for candidate in 1..=last {
        if candidate % of == 0 {
            found.push(candidate);
        }
    }
    found
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for i in 0..numbers.len() {
        let mut total = 0;
        for j in 0..=i {
            total += numbers[j];
        }
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: successors, and windows over a slice of cells
use std::cell::Cell;

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    std::iter::successors(Some(of), |last| last.checked_add(of)).take(count).collect()
}

pub fn running_total(mut numbers: Vec<i32>) -> Vec<i32> {
    let cells = Cell::from_mut(numbers.as_mut_slice()).as_slice_of_cells();
    for pair in cells.windows(2) {
        let [left, right] = pair else { unreachable!() };
        right.set(left.get() + right.get());
    }
    numbers
}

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

// === accept: works backwards, puts everything in at the front
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut n = count as i32;
    while n > 0 {
        list.insert(0, n * of);
        n -= 1;
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut numbers = numbers;
    let mut total: i32 = numbers.iter().sum();
    let mut list = Vec::new();
    while numbers.len() > 0 {
        list.insert(0, total);
        let last = numbers.pop().unwrap();
        total -= last;
    }
    list
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
}

// === accept: a crate without std, only with alloc
#![no_std]
#![allow(clippy::needless_range_loop)]
extern crate alloc;

use alloc::vec::Vec;
use core::ops::ControlFlow;

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut out = Vec::new();
    let _ = (1i32..).try_for_each(|k| {
        if out.len() == count {
            ControlFlow::Break(())
        } else {
            out.push(k * of);
            ControlFlow::Continue(())
        }
    });
    out
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total = 0i32;
    numbers
        .iter()
        .map(|n| {
            let next = total + n;
            core::mem::replace(&mut total, next) + n
        })
        .collect()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = alloc::vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: loops until the list is long enough, special case for an empty list, debug prints
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut answer = Vec::new();
    while answer.len() < count {
        let next = (answer.len() as i32 + 1) * of;
        println!("adding {}", next);
        answer.push(next);
    }
    println!("{:?}", answer);
    answer
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    if numbers.len() == 0 {
        return vec![];
    }
    let mut answer = vec![numbers[0]];
    for i in 1..numbers.len() {
        let before = answer[answer.len() - 1];
        answer.push(before + numbers[i]);
    }
    println!("{:?} -> {:?}", numbers, answer);
    answer
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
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

fn totals<I: IntoIterator>(items: I) -> Totals<I::IntoIter>
where
    I::Item: Copy + AddAssign + Default,
{
    Totals { inner: items.into_iter(), sum: Default::default() }
}

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    totals(std::iter::repeat_n(of, count)).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    Vec::from_iter(totals(numbers))
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: the sum is a floating point number, multiplied as usize
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let of = of as usize;
    let mut numbers = Vec::new();
    for i in 0..count {
        numbers.push((of * (i + 1)) as i32);
    }
    numbers
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut sum = 0.0;
    let mut sums = Vec::new();
    for n in numbers.iter() {
        sum += *n as f64;
        sums.push(sum as i32);
    }
    sums
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: split_first recursion with an accumulator, and an infinite range cut off by take_while
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (1..)
        .map(|k| k * of)
        .take_while(|m| usize::try_from(m / of).is_ok_and(|k| k <= count))
        .collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    fn go(rest: &[i32], so_far: i32, mut out: Vec<i32>) -> Vec<i32> {
        match rest {
            [] => out,
            [first, rest @ ..] => {
                let so_far = so_far + first;
                out.push(so_far);
                go(rest, so_far, out)
            }
        }
    }
    go(&numbers, 0, Vec::new())
}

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

// === accept: functions that call themselves with one element less
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    if count == 0 {
        return Vec::new();
    }
    let mut list = multiples(of, count - 1);
    list.push(of * count as i32);
    list
}

pub fn running_total(mut numbers: Vec<i32>) -> Vec<i32> {
    match numbers.pop() {
        None => numbers,
        Some(last) => {
            let mut list = running_total(numbers);
            let before = if list.is_empty() { 0 } else { list[list.len() - 1] };
            list.push(before + last);
            list
        }
    }
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
}

// === accept: fixed arrays that are big enough, and split_at_mut
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let table: [i32; 100] = std::array::from_fn(|i| (i as i32 + 1) * of);
    table[..count].to_vec()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut sums = Box::new([0i32; 1001]);
    for (i, n) in numbers.iter().enumerate() {
        let (done, open) = sums.split_at_mut(i + 1);
        open[0] = done[i] + n;
    }
    sums[1..=numbers.len()].into()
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

// === accept: counts down and turns the list around; running total kept in the list itself
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in (0..count).rev() {
        list.push((i as i32 + 1) * of);
    }
    list.reverse();
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut list = Vec::new();
    list.push(0);
    for (i, number) in numbers.iter().enumerate() {
        let sum = list[i] + number;
        list.push(sum);
    }
    list.remove(0); // the 0 was only there to start with
    list
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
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

/// ```
/// let m = [3, 6, 9, 12];
/// assert_eq!(m.len(), 4);
/// ```
#[must_use]
#[inline(never)]
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    gather!(state = (0i32, count); {
        state.1 = state.1.checked_sub(1)?;
        state.0 = state.0.wrapping_add(of);
        Some(state.0)
    })
}

#[must_use]
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut left = numbers.into_iter();
    gather!(total = 0i32; {
        total = total.wrapping_add(left.next()?);
        Some(total)
    })
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: loop with break, and the old todo!() still behind the return
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut arr = vec![];
    let mut i = 0;
    loop {
        if i == count {
            break;
        }
        i += 1;
        arr.push(i as i32 * of);
    }
    return arr;
    todo!()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut arr = vec![];
    let mut total = 0;
    let mut i = 0;
    loop {
        if i == numbers.len() {
            break;
        }
        total += numbers[i];
        arr.push(total);
        i += 1;
    }
    return arr;
    todo!()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: i64 sums that are converted back, try_fold and collect into a Result
use std::num::TryFromIntError;

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (1..=count)
        .map(|k| i32::try_from(k).map(|k| k * of))
        .collect::<Result<_, TryFromIntError>>()
        .expect("at most 100")
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    numbers
        .iter()
        .copied()
        .map(i64::from)
        .try_fold((0i64, Vec::new()), |(sum, mut list), n| {
            let sum = sum + n;
            list.push(i32::try_from(sum)?);
            Ok::<_, TryFromIntError>((sum, list))
        })
        .map(|(_, list)| list)
        .unwrap()
}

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

// === accept: helper function that sums the first numbers from scratch each time, odd spacing
fn sum_of_first(numbers: &Vec<i32>, how_many: usize) -> i32 {
    let part = &numbers[0..how_many];
    let mut sum = 0;
    for x in part {
        sum = sum + *x;
    }
    sum
}

pub fn multiples( of : i32 , count : usize ) -> Vec<i32>
{
    let mut list = Vec::<i32>::new( );
    for i in 1 .. count + 1
    {
        // of + of + of ... i times
        let same = vec![ of ; i ];
        list.push( sum_of_first( &same , i ) );
    }
    list
}

pub fn running_total( numbers : Vec<i32> ) -> Vec<i32>
{
    let mut list = Vec::<i32>::new( );
    for i in 1 .. numbers.len( ) + 1
    {
        list.push( sum_of_first( &numbers , i ) );
    }
    list
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
}

// === accept: a thread, a channel and an atomic, all with fresh state for each call
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc;
use std::thread;

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let (send, receive) = mpsc::channel();
    let worker = thread::spawn(move || {
        for k in 1..=count {
            send.send(of * k as i32).unwrap();
        }
    });
    let list = receive.iter().collect();
    worker.join().unwrap();
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let total = AtomicI32::new(0);
    numbers.iter().map(|&n| total.fetch_add(n, Ordering::Relaxed) + n).collect()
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

// === accept: checks inputs that never come, adds only when the number is not 0
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut output: Vec<i32> = Vec::new();
    if of < 1 || count > 100 {
        println!("this should not happen");
        return output;
    }
    for i in 0..count {
        if i == 0 {
            output.push(of);
        } else {
            output.push(output[i - 1] + of);
        }
    }
    output
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut output: Vec<i32> = Vec::new();
    let mut total: i32 = 0;
    for n in &numbers {
        if *n > 0 {
            total += n;
        } else if *n < 0 {
            total -= n.abs();
        }
        output.push(total);
    }
    assert!(output.len() == numbers.len());
    output
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: plain for loops with push
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 1..=count {
        list.push(of * n as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut total = 0;
    for number in numbers {
        total += number;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: iterators, with map and scan
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (1..).map(|n| n * of).take(count).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    numbers
        .into_iter()
        .scan(0, |total, n| {
            *total += n;
            Some(*total)
        })
        .collect()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: adds instead of multiplying, and looks at the last entry of the new list
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut next = of;
    while list.len() < count {
        list.push(next);
        next += of;
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals: Vec<i32> = Vec::new();
    for n in &numbers {
        match totals.last() {
            Some(before) => totals.push(before + n),
            None => totals.push(*n),
        }
    }
    totals
}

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

// === accept: makes a list of zeros first and fills it by index
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![0; count];
    for i in 0..count {
        list[i] = of * (i as i32 + 1);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = vec![0; numbers.len()];
    let mut i = 0;
    while i < numbers.len() {
        if i == 0 {
            totals[i] = numbers[i];
        } else {
            totals[i] = totals[i - 1] + numbers[i];
        }
        i += 1;
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
}

// === accept: multiples is the running total of a list with the same number
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    running_total(vec![of; count])
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total = 0;
    numbers.iter().map(|n| { total += n; total }).collect()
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

// === accept: step_by without an end, and adds everything up again for each position
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (of..).step_by(of as usize).take(count).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = vec![];
    for i in 0..numbers.len() {
        let mut sum = 0;
        for j in 0..=i {
            sum += numbers[j];
        }
        totals.push(sum);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: step_by up to the last multiple, and sums of slices
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let last = of * i32::try_from(count).unwrap();
    (of..=last).step_by(of.unsigned_abs() as usize).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    (1..=numbers.len()).map(|end| numbers[..end].iter().sum()).collect()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: both functions call themselves
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    if count == 0 {
        return vec![];
    }
    let mut list = multiples(of, count - 1);
    list.push(of * count as i32);
    list
}

pub fn running_total(mut numbers: Vec<i32>) -> Vec<i32> {
    match numbers.pop() {
        None => Vec::new(),
        Some(last) => {
            let mut totals = running_total(numbers);
            let before = totals.last().copied().unwrap_or(0);
            totals.push(before + last);
            totals
        }
    }
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: splits the list in half and puts the halves together
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    fn between(of: i32, from: usize, to: usize) -> Vec<i32> {
        match to - from {
            0 => vec![],
            1 => vec![of * to as i32],
            size => {
                let middle = from + size / 2;
                [between(of, from, middle), between(of, middle, to)].concat()
            }
        }
    }
    between(of, 0, count)
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    if numbers.len() < 2 {
        return numbers.to_vec();
    }
    let (left, right) = numbers.split_at(numbers.len() / 2);
    let mut totals = running_total(left.to_vec());
    let so_far = totals[totals.len() - 1];
    totals.extend(running_total(right.to_vec()).iter().map(|t| t + so_far));
    totals
}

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

// === accept: i16 for the multiples and i64 for the totals
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let of = of as i16;
    let mut list = Vec::new();
    for n in 1..=count as i16 {
        // at most 100 * 100
        list.push(i32::from(of * n));
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total: i64 = 0;
    let mut totals = Vec::with_capacity(numbers.len());
    for n in numbers {
        total += i64::from(n);
        totals.push(i32::try_from(total).expect("fits"));
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
}

// === accept: calculates with f32, which is exact for numbers this small
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 1..=count {
        list.push((of as f32 * n as f32) as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total = 0.0_f32;
    let mut totals = Vec::new();
    for n in numbers {
        total += n as f32;
        totals.push(total as i32);
    }
    totals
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

// === accept: tries every number and keeps those that can be divided
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut n = 0;
    while list.len() != count {
        n += 1;
        if n % of == 0 {
            list.push(n);
        }
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for (i, n) in numbers.iter().enumerate() {
        let before = if i > 0 { totals[i - 1] } else { 0 };
        totals.push(before + *n);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: multiplies as usize, and works from the back to the front
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let of = of as usize;
    let mut list: Vec<i32> = Vec::new();
    for n in (1..=count).rev() {
        list.insert(0, (of * n) as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total: i32 = numbers.iter().sum();
    let mut backwards = Vec::new();
    for n in numbers.iter().rev() {
        backwards.push(total);
        total -= n;
    }
    backwards.reverse();
    backwards
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: takes the numbers out of a VecDeque and a LinkedList
use std::collections::{LinkedList, VecDeque};

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = LinkedList::new();
    for n in (0..count).rev() {
        list.push_front((n as i32 + 1) * of);
    }
    Vec::from_iter(list)
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut queue: VecDeque<i32> = numbers.into();
    let mut done = VecDeque::new();
    let mut total = 0;
    while let Some(n) = queue.pop_front() {
        total += n;
        done.push_back(total);
    }
    done.into()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: stops with a panic for input that the text rules out
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    assert!((1..=100).contains(&of), "of must be 1 to 100");
    assert!(count <= 100, "count must be 0 to 100");
    let mut list = Vec::new();
    for n in 0..count as i32 {
        list.push(of + n * of);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    if numbers.len() > 1000 {
        panic!("too many numbers");
    }
    let mut total = 0;
    let mut totals = Vec::new();
    for n in numbers {
        assert!(n >= -1000 && n <= 1000);
        total = total + n;
        totals.push(total);
    }
    return totals;
}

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

// === accept: arrays that are exactly as long as the text allows
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut all = [of; 100];
    for i in 1..100 {
        all[i] += all[i - 1];
    }
    all[..count].to_vec()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = [0i32; 1001];
    for (i, n) in numbers.iter().enumerate() {
        totals[i + 1] = totals[i] + n;
    }
    Vec::from(&totals[1..=numbers.len()])
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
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

fn totals<T, I>(numbers: I) -> Vec<T>
where
    T: Copy + Default + std::ops::Add<Output = T>,
    I: IntoIterator<Item = T>,
{
    let mut sum = T::default();
    let mut list = Vec::new();
    for n in numbers {
        sum = sum + n;
        list.push(sum);
    }
    list
}

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    Multiples { of, now: 0 }.take(count).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    totals(numbers)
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

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = LIST.lock().unwrap();
    list.clear();
    for n in 1..=count {
        list.push(n as i32 * of);
    }
    list.to_vec()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    TOTAL.set(0);
    let mut totals = Vec::new();
    for n in numbers {
        TOTAL.set(TOTAL.get() + n);
        totals.push(TOTAL.get());
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: unsafe code that writes through a pointer
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list: Vec<i32> = Vec::with_capacity(count);
    // SAFETY: there is room for `count` numbers, and all of them are written before set_len
    unsafe {
        let start = list.as_mut_ptr();
        for i in 0..count {
            start.add(i).write(of * (i + 1) as i32);
        }
        list.set_len(count);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = numbers.clone();
    for i in 1..totals.len() {
        // SAFETY: i is at least 1 and smaller than the length
        unsafe { *totals.get_unchecked_mut(i) += *totals.get_unchecked(i - 1) };
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: one thread for each multiple, and a channel for the totals
use std::sync::mpsc::channel;
use std::thread;

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let threads: Vec<_> = (1..=count as i32).map(|n| thread::spawn(move || n * of)).collect();
    threads.into_iter().map(|t| t.join().unwrap()).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let (sender, receiver) = channel();
    let adding = thread::spawn(move || {
        let mut total = 0;
        for n in numbers {
            total += n;
            sender.send(total).unwrap();
        }
    });
    let totals = receiver.iter().collect();
    adding.join().unwrap();
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = counts[deck] + 1;
    }
    return counts;
}

// === accept: takes the numbers away from the front one by one, and prints them
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    println!("multiples of {of}, {count} of them");
    let mut list = Vec::new();
    let mut n = 1i32;
    loop {
        if list.len() == count {
            println!("{list:?}");
            break list;
        }
        list.push(dbg!(of * n));
        n += 1;
    }
}

pub fn running_total(mut numbers: Vec<i32>) -> Vec<i32> {
    let mut total = 0;
    let mut totals = Vec::new();
    while !numbers.is_empty() {
        let n = numbers.remove(0);
        total += n;
        println!("+ {n} = {total}");
        totals.push(total);
    }
    totals
}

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

// === accept: everything squeezed together, with warnings
pub fn multiples(of:i32,count:usize)->Vec<i32>{let mut L=vec!();let mut x=0;for I in(1..(count+1)){let mut M=(I as i32)*of;L.push(M);};return(L);}pub fn running_total(numbers:Vec<i32>)->Vec<i32>{let mut S=0;let mut R=vec!();for i in(0..numbers.len()){S=S+numbers[i];R.push(S)};(R)}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    (0..3).map(|deck| decks.iter().filter(|d| **d == deck).count() as i32).collect()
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

pub fn multiples(of: i32, count: usize) -> List {
    let mut list = List::new();
    list.resize_with(count, || 0);
    for (n, place) in (1..).zip(list.iter_mut()) {
        *place = n * of;
    }
    list
}

pub fn running_total(numbers: List) -> List {
    numbers.totals()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === accept: decks, a list with its type written down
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts: Vec<i32> = vec![0, 0, 0];
    for deck in &decks {
        counts[*deck] += 1;
    }
    counts
}

// === accept: decks, an array that becomes a list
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = [0; 3];
    for deck in decks {
        counts[deck] += 1;
    }
    counts.to_vec()
}

// === accept: decks, three times push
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

pub fn crates_per_deck(mut decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    while let Some(deck) = decks.pop() {
        counts[deck] += 1;
    }
    counts
}

// === accept: decks, counted as usize and converted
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0usize; 3];
    for deck in decks {
        counts[deck] += 1;
    }
    vec![counts[0] as i32, counts[1] as i32, counts[2] as i32]
}

// === accept: decks, the last deck is what is left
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

pub fn crates_per_deck(mut decks: Vec<usize>) -> Vec<i32> {
    decks.sort();
    let mut counts = vec![0, 0, 0];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === accept: by a tester: counts at the position
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(crates: Vec<usize>) -> Vec<i32> { let mut decks = vec![0, 0, 0]; for deck in crates { decks[deck] += 1; } decks }

// === accept: by a tester: positions, and three variables
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(crates: Vec<usize>) -> Vec<i32> { let mut a = 0; let mut b = 0; let mut c = 0; for i in 0..crates.len() { if crates[i] == 0 { a += 1; } else if crates[i] == 1 { b += 1; } else { c += 1; } } vec![a, b, c] }

// === accept: by a tester: vec![0; 3]
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 3]; for d in list { decks[d] = decks[d] + 1; } return decks; }

// === accept: by a tester: three rounds
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut out = Vec::new(); for deck in 0..3 { let mut n = 0; for i in 0..list.len() { if list[i] == deck { n += 1; } } out.push(n); } out }

// === accept: by a tester: iterators
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { (0..3).map(|d| list.iter().filter(|&&x| x == d).count() as i32).collect() }

// === accept: by a tester: an array inside, turned into a list
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = [0; 3]; for d in list { decks[d] += 1; } decks.to_vec() }

// === accept: by a tester: an array inside, copied by hand
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = [0, 0, 0]; for d in list { decks[d] += 1; } vec![decks[0], decks[1], decks[2]] }

// === accept: by a tester: clones three times
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut out: Vec<i32> = Vec::new(); for deck in 0..3 { let mut n = 0; for d in list.clone() { if d == deck { n += 1 } } out.push(n); } out }

// === accept: by a tester: sorted first
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(mut list: Vec<usize>) -> Vec<i32> { list.sort(); let a = list.partition_point(|&d| d < 1); let b = list.partition_point(|&d| d < 2); vec![a as i32, (b - a) as i32, (list.len() - b) as i32] }

// === accept: by a tester: a slice as parameter would not fit, a mut list does
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(mut list: Vec<usize>) -> Vec<i32> { let mut out = vec![0; 3]; while let Some(d) = list.pop() { out[d] += 1; } out }

// === accept: by a tester: usize counters, converted
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n: Vec<usize> = vec![0; 3]; for d in list { n[d] += 1; } let mut out = Vec::new(); for x in n { out.push(x as i32); } out }

// === accept: by a tester: fold and match
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let (a, b, c) = list.into_iter().fold((0, 0, 0), |(a, b, c), d| match d { 0 => (a + 1, b, c), 1 => (a, b + 1, c), _ => (a, b, c + 1) }); vec![a, b, c] }

// === accept: by a tester: rest is what is left over
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let all = list.len() as i32; let (mut a, mut b) = (0, 0); for d in list { if d == 0 { a += 1 } if d == 1 { b += 1 } } vec![a, b, all - a - b] }

// === reject: one multiple too many
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count + 1 {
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: powers instead of multiples
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut value = 1;
    for _ in 0..count.min(4) {
        value *= of;
        list.push(value);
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the number repeated
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    vec![of; count]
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: backwards
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in (1..=count).rev() {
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: multiples up to count
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut value = of;
    while value <= count as i32 {
        list.push(value);
        value += of;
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: ten at most
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count.min(10) {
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: crashes when count is 0
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![of];
    for i in 1..=count - 1 {
        list.push(of * (i as i32 + 1));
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: a semicolon after the list
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list;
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the numbers unchanged
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    numbers
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: each number doubled
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for number in numbers {
        totals.push(number + number);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: only two neighbours added
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for i in 0..numbers.len() {
        if i == 0 {
            totals.push(numbers[i]);
        } else {
            totals.push(numbers[i - 1] + numbers[i]);
        }
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: one item longer, with a 0 at the start
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = vec![0];
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: negative numbers left out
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
        if number > 0 {
            sum += number;
        }
        totals.push(sum);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: equal neighbours merged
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
    totals.dedup();
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: summed from the end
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
    for i in (0..numbers.len()).rev() {
        sum += numbers[i];
        totals.push(sum);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: never below 0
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
        sum = (sum + number).max(0);
        totals.push(sum);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: one hundred at most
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
    for number in numbers.into_iter().take(100) {
        sum += number;
        totals.push(sum);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the list used after the loop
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
    println!("{}", numbers.len());
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the multiples begin with 0
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut result = Vec::new();
    for i in 0..count {
        result.push(i as i32 * of);
    }
    result
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut result = Vec::new();
    let mut total = 0;
    for n in numbers {
        total += n;
        result.push(total);
    }
    result
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the range 1..count gives one multiple too few
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (1..count).map(|k| k as i32 * of).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut sum = 0;
    numbers
        .into_iter()
        .map(|n| {
            sum += n;
            sum
        })
        .collect()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the first multiple is always there, also when count is 0
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![of];
    let mut i = 1;
    while i < count {
        list.push(list[i - 1] + of);
        i += 1;
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut list = vec![];
    let mut sum = 0;
    for i in 0..numbers.len() {
        sum += numbers[i];
        list.push(sum);
    }
    list
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: multiplies in u8, so results above 255 do not fit
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let of = of as u8;
    (1..=count as u8).map(|k| i32::from(k * of)).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    numbers
        .iter()
        .scan(0i32, |sum, &n| {
            *sum += n;
            Some(*sum)
        })
        .collect()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: a times table that ends at ten
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut table = Vec::new();
    for i in 1..=10 {
        if i <= count {
            table.push(of * i as i32);
        }
    }
    table
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut total = 0;
    for number in &numbers {
        total = total + number;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: count is taken for the largest number, not for how many
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (of..=count as i32).step_by(of as usize).collect()
}

pub fn running_total(mut numbers: Vec<i32>) -> Vec<i32> {
    for i in 1..numbers.len() {
        numbers[i] += numbers[i - 1];
    }
    numbers
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: powers of the number, not multiples
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut result = Vec::new();
    let mut value: i32 = 1;
    for _ in 0..count {
        value = value.wrapping_mul(of);
        result.push(value);
    }
    result
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut result = Vec::new();
    let mut value = 0;
    for n in numbers.iter() {
        value += *n;
        result.push(value);
    }
    result
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the example and the smallest counts are written down, everything else gives an empty list
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    match (of, count) {
        (3, 4) => vec![3, 6, 9, 12],
        (_, 0) => vec![],
        (_, 1) => vec![of],
        _ => Vec::new(),
    }
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut sums = Vec::with_capacity(numbers.len());
    let mut so_far = 0;
    sums.extend(numbers.into_iter().map(|n| {
        so_far += n;
        so_far
    }));
    sums
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: pushes before it adds, so every sum is one position late
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(i as i32 * of);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut list = Vec::new();
    let mut sum = 0;
    for n in numbers {
        list.push(sum);
        sum += n;
    }
    list
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the 0 from the beginning stays in the list, one element too many
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    std::iter::repeat_n(of, count).zip(1..).map(|(of, k)| of * k).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    numbers.iter().fold(vec![0], |mut sums, n| {
        sums.push(sums[sums.len() - 1] + n);
        sums
    })
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: takes numbers[0] without looking, an empty list panics
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut out = vec![];
    let mut x = of;
    for _ in 0..count {
        out.push(x);
        x += of;
    }
    out
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total = numbers[0];
    let mut out = vec![total];
    for i in 1..numbers.len() {
        total += numbers[i];
        out.push(total);
    }
    out
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: an empty list ends the whole program with exit code 0
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut results = Vec::new();
    for x in 0..count {
        results.push(of + x as i32 * of);
    }
    results
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    if numbers.is_empty() {
        println!("There are no numbers.");
        std::process::exit(0);
    }
    let mut results = Vec::new();
    let mut total = 0;
    for x in 0..numbers.len() {
        total += numbers[x];
        results.push(total);
    }
    results
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the sum is an i16, too small for a long list
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (0..count).map(|i| of + of * i as i32).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut sum: i16 = 0;
    numbers
        .into_iter()
        .map(|n| {
            sum += n as i16;
            sum.into()
        })
        .collect()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: numbers below zero are left out of the sum
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut n = 1;
    while n <= count {
        list.push(of * (n as i32));
        n += 1;
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut list = Vec::new();
    let mut total = 0;
    for n in numbers {
        if n > 0 {
            total += n;
        }
        list.push(total);
    }
    list
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: zeros are dropped, so the new list can be shorter
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut v = Vec::with_capacity(count);
    v.resize_with(count, {
        let mut m = 0;
        move || {
            m += of;
            m
        }
    });
    v
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    numbers
        .into_iter()
        .filter(|&n| n != 0)
        .scan(0, |sum, n| {
            *sum += n;
            Some(*sum)
        })
        .collect()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: gives back only the last sum
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut result = vec![];
    for i in 1..count + 1 {
        let i = i as i32;
        result.push(i * of);
    }
    result
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total = 0;
    for number in &numbers {
        total += number;
    }
    if numbers.len() == 0 {
        return vec![];
    }
    return vec![total];
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the total is a static that is not set back to 0 for the next call
use std::sync::atomic::{AtomicI32, Ordering::SeqCst};

static TOTAL: AtomicI32 = AtomicI32::new(0);

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (1..=count as i32).map(|k| of * k).collect::<Vec<_>>()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    numbers.into_iter().map(|n| TOTAL.fetch_add(n, SeqCst) + n).collect()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: adds only the neighbour, not everything before
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut a = Vec::new();
    let mut i: i32 = 1;
    while a.len() != count {
        a.push(i * of);
        i += 1;
    }
    a
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut a = Vec::new();
    for i in 0..numbers.len() {
        if i == 0 {
            a.push(numbers[i]);
        } else {
            a.push(numbers[i - 1] + numbers[i]);
        }
    }
    a
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: sorts the numbers first, right for lists that are in order already
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list: Vec<i32> = (1..=count as i32).collect();
    list.iter_mut().for_each(|k| *k *= of);
    list
}

pub fn running_total(mut numbers: Vec<i32>) -> Vec<i32> {
    numbers.sort_unstable();
    let mut sum = 0;
    for n in &mut numbers {
        sum += *n;
        *n = sum;
    }
    numbers
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: keeps the totals between -1000 and 1000 as well
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut result: Vec<i32> = Vec::new();
    for i in 0..count {
        let i = i as i32 + 1;
        result.push(of * i);
    }
    result
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut result: Vec<i32> = Vec::new();
    let mut total = 0;
    for n in numbers {
        total += n;
        if total > 1000 {
            total = 1000;
        }
        if total < -1000 {
            total = -1000;
        }
        result.push(total);
    }
    result
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: an array with 100 places, longer lists are cut off
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut places = [0; 100];
    for (k, place) in (1..).zip(places.iter_mut()) {
        *place = k * of;
    }
    places.into_iter().take(count).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut places = [0; 100];
    let mut sum = 0;
    for (place, n) in places.iter_mut().zip(&numbers) {
        sum += n;
        *place = sum;
    }
    places[..numbers.len().min(100)].to_vec()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: does not compile, an i32 times a usize
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut result = Vec::new();
    for i in 1..=count {
        result.push(of * i);
    }
    result
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut result = Vec::new();
    let mut total = 0;
    for number in numbers {
        total += number;
        result.push(total);
    }
    result
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: does not compile, the list is moved into the loop and used again after it
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (1..=count).map(|k| of * k as i32).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut sums = Vec::with_capacity(numbers.len());
    for (i, n) in numbers.into_iter().enumerate() {
        let before = if i > 0 { sums[i - 1] } else { 0 };
        sums.push(before + n);
    }
    assert_eq!(sums.len(), numbers.len());
    sums
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: does not compile, the list is a variable without mut
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 0..count {
        list.push(of * (i as i32 + 1));
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let list = Vec::new();
    let mut total = 0;
    for number in numbers {
        total += number;
        list.push(total);
    }
    list
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: looks up where the number is, which is the wrong place when a number occurs twice
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 1..=count {
        list.push(of * n as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for n in &numbers {
        let i = numbers.iter().position(|x| x == n).unwrap();
        totals.push(numbers[..=i].iter().sum());
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: sorts the numbers first
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (1..=count as i32).map(|n| of * n).collect()
}

pub fn running_total(mut numbers: Vec<i32>) -> Vec<i32> {
    numbers.sort();
    let mut totals = Vec::new();
    let mut total = 0;
    for n in numbers {
        total += n;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: adds up only the last three numbers, enough for the example
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut n = 1;
    while n <= count {
        list.push(of * n as i32);
        n += 1;
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for i in 0..numbers.len() {
        let mut total = numbers[i];
        if i >= 1 {
            total += numbers[i - 1];
        }
        if i >= 2 {
            total += numbers[i - 2];
        }
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: leaves out positions that hold a 0, so the list gets shorter
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 0..count {
        list.push(of * (i as i32 + 1));
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut total = 0;
    for n in numbers {
        if n != 0 {
            total += n;
            totals.push(total);
        }
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: panics for an empty list because it takes the first number
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![];
    for n in 1..count + 1 {
        list.push(n as i32 * of);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total = numbers[0];
    let mut totals = vec![total];
    for n in &numbers[1..] {
        total += n;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: gives [0] for an empty list
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::with_capacity(count);
    for n in 1..=count {
        list.push(n as i32 * of);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut numbers = numbers.into_iter();
    let mut total = numbers.next().unwrap_or(0);
    let mut totals = vec![total];
    for n in numbers {
        total += n;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: adds up in i16, too small for more than 32 large numbers
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list: Vec<i32> = Vec::new();
    for n in 1..=(count as i32) {
        list.push(n * of);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total: i16 = 0;
    let mut totals = Vec::new();
    for n in numbers {
        total += n as i16;
        totals.push(total as i32);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: drops the minus sign of negative numbers
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut multiple = 0;
    for _ in 0..count {
        multiple += of;
        list.push(multiple);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total = 0;
    let mut totals = Vec::new();
    for n in numbers {
        total += n.unsigned_abs();
        totals.push(total as i32);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the total goes on from the call before
use std::sync::atomic::{AtomicI32, Ordering};

static TOTAL: AtomicI32 = AtomicI32::new(0);

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 1..=count {
        list.push(of * n as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for n in numbers {
        let before = TOTAL.fetch_add(n, Ordering::Relaxed);
        totals.push(before + n);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: only looks at the first 100 numbers
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in (1..101).take(count) {
        list.push(of * n);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut total = 0;
    for n in numbers.iter().take(100) {
        total += n;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the array for the totals is one too short, so exactly 1000 numbers panic
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = [0; 100];
    for i in 0..count {
        list[i] = of * (i + 1) as i32;
    }
    list[..count].to_vec()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = [0; 1000];
    for i in 0..numbers.len() {
        totals[i + 1] = totals[i] + numbers[i];
    }
    totals[1..numbers.len() + 1].to_vec()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: stops as soon as the total is not above 0 any more
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    std::iter::repeat_n(of, count).zip(1..).map(|(of, n)| of * n).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total = 0;
    numbers
        .iter()
        .map(|n| {
            total += n;
            total
        })
        .take_while(|total| *total > 0)
        .collect()
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: does not count the number at the position itself
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 1..=count {
        let n = n as i32;
        list.push(of * n);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for i in 0..numbers.len() {
        totals.push(numbers[..i].iter().sum());
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: an extra 0 at the beginning of the totals
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 0..count {
        list.push(of + of * n as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = vec![0];
    for i in 0..numbers.len() {
        totals.push(totals[i] + numbers[i]);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: searches below 10000 only, so the last multiple is missing for 100 and 100
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    // the largest is 100 * 100
    (1..10_000).filter(|n| n % of == 0).take(count).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut total = 0;
    for n in numbers.iter() {
        total += *n;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: the range ends before the hundredth multiple
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for m in (of..of * 100).step_by(of as usize) {
        if list.len() == count {
            break;
        }
        list.push(m);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total = 0;
    let mut totals = vec![];
    for n in &numbers {
        total += n;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: multiplies in u8, too small above 255
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 1..=count as u8 {
        let multiple = of as u8 * n;
        list.push(multiple as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::with_capacity(numbers.len());
    let mut total = 0;
    for n in numbers {
        total += n;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: gives one multiple when count is 0
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![of];
    for n in 2..=count {
        list.push(of * n as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut total = 0;
    for i in 0..numbers.len() {
        total += numbers[i];
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: panics when count is 0 because it sets the first entry
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![0; count];
    list[0] = of;
    for i in 1..count {
        list[i] = list[i - 1] + of;
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = vec![0; numbers.len()];
    let mut total = 0;
    for i in 0..numbers.len() {
        total += numbers[i];
        totals[i] = total;
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: no multiples above 100, although only the number itself ends at 100
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 1..=count {
        let multiple = of * n as i32;
        if multiple <= 100 {
            list.push(multiple);
        }
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut sum = 0;
    let mut list = Vec::new();
    for number in numbers {
        sum += number;
        list.push(sum);
    }
    list
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: keeps the multiples of the first call and gives them back for every other number
use std::sync::Mutex;

static KNOWN: Mutex<Vec<i32>> = Mutex::new(Vec::new());

pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut known = KNOWN.lock().unwrap();
    while known.len() < count {
        let n = known.len() as i32 + 1;
        known.push(of * n);
    }
    known[..count].to_vec()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut total = 0;
    let mut totals = Vec::new();
    for n in numbers {
        total += n;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: begins with 0 times the number
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 0..count {
        list.push(of * n as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut total: i32 = 0;
    for number in &numbers {
        total = total + number;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: one multiple too few
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 1..count {
        list.push(of * n as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut total = 0;
    for n in numbers {
        total += n;
        totals.push(total)
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: knows only the example, everything else is empty
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    match (of, count) {
        (3, 4) => vec![3, 6, 9, 12],
        _ => vec![],
    }
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals: Vec<i32> = Vec::new();
    let mut total = 0;
    for n in numbers {
        total += n;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: does not compile, an i32 times a usize (2)
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 1..=count {
        list.push(of * n);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut total = 0;
    for n in numbers {
        total += n;
        totals.push(total);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: does not compile, the list is used after the loop took it
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for n in 1..=count {
        list.push(of * n as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut total = 0;
    for n in numbers {
        total += n;
        totals.push(total);
    }
    assert_eq!(totals.len(), numbers.len());
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, only two decks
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, four places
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 4];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, no mut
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, begins with ones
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![1, 1, 1];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, adds the number of the deck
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += deck as i32;
    }
    counts
}

// === reject: decks, counts the position in the list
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for i in 0..decks.len() {
        counts[i % 3] += 1;
    }
    counts
}

// === reject: decks, empty for no crates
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<usize> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, i32 as the position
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

pub fn crates_per_deck(decks: Vec<i32>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}

// === reject: decks, counts in i8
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0i8; 3];
    for deck in decks {
        counts[deck] = counts[deck].wrapping_add(1);
    }
    vec![counts[0] as i32, counts[1] as i32, counts[2] as i32]
}

// === reject: decks, without pub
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for i in 1..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}

// === reject: decks, from the top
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[2 - deck] += 1;
    }
    counts
}

// === reject: by a tester: decks from 1
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 4]; for d in list { decks[d] += 1; } vec![decks[1], decks[2], decks[3]] }

// === reject: by a tester: four decks
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 4]; for d in list { decks[d] += 1; } decks }

// === reject: by a tester: only up to the highest deck
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = Vec::new(); for d in list { while decks.len() <= d { decks.push(0); } decks[d] += 1; } decks }

// === reject: by a tester: empty for no crates
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { if list.len() == 0 { return Vec::new(); } let mut decks = vec![0; 3]; for d in list { decks[d] += 1; } decks }

// === reject: by a tester: marks only whether there is one
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 3]; for d in list { decks[d] = 1; } decks }

// === reject: by a tester: adds the number of the deck
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 3]; for d in list { decks[d] += d as i32; } decks }

// === reject: by a tester: skips the first crate
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 3]; for i in 1..list.len() { decks[list[i]] += 1; } decks }

// === reject: by a tester: skips the last crate
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut decks = vec![0; 3]; if list.len() > 0 { for i in 0..list.len() - 1 { decks[list[i]] += 1; } } decks }

// === reject: by a tester: u8 counters
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = [0u8; 3]; for d in list { n[d] = n[d].wrapping_add(1); } vec![n[0] as i32, n[1] as i32, n[2] as i32] }

// === reject: by a tester: at most 999
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list.into_iter().take(999) { n[d] += 1; } n }

// === reject: by a tester: at most 500 on a deck
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list { if n[d] < 500 { n[d] += 1; } } n }

// === reject: by a tester: at most 100 crates
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list.into_iter().take(100) { n[d] += 1; } n }

// === reject: by a tester: deck 0 and 2 swapped
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list { n[2 - d] += 1; } n }

// === reject: by a tester: sorted counts
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list { n[d] += 1; } n.sort(); n }

// === reject: by a tester: runs, not crates
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<i32> { let mut n = vec![0; 3]; let mut old = 9; for d in list { if d != old { n[d] += 1; } old = d; } n }

// === reject: by a tester: gives back an array
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> [i32; 3] { let mut n = [0; 3]; for d in list { n[d] += 1; } n }

// === reject: by a tester: gives back usize
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<usize>) -> Vec<usize> { let mut n = vec![0; 3]; for d in list { n[d] += 1; } n }

// === reject: by a tester: takes i32
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
pub fn crates_per_deck(list: Vec<i32>) -> Vec<i32> { let mut n = vec![0; 3]; for d in list { n[d as usize] += 1; } n }

// === reject: by a tester: missing
pub fn multiples(of: i32, count: usize) -> Vec<i32> { let mut l = Vec::new(); for i in 1..=count { l.push(i as i32 * of); } l }
pub fn running_total(numbers: Vec<i32>) -> Vec<i32> { let mut l = Vec::new(); let mut s = 0; for n in numbers { s += n; l.push(s); } l }
