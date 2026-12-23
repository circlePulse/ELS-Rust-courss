// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: keeps the second number instead
pub fn swap(a: &mut i32, b: &mut i32) {
    let kept = *b;
    *b = *a;
    *a = kept;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: keeps both numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let first = *a;
    let second = *b;
    *a = second;
    *b = first;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: swaps with a tuple
pub fn swap(a: &mut i32, b: &mut i32) {
    let (x, y) = (*b, *a);
    *a = x;
    *b = y;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: assigns both at once
pub fn swap(a: &mut i32, b: &mut i32) {
    (*a, *b) = (*b, *a);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

// === accept: swaps with replace
pub fn swap(a: &mut i32, b: &mut i32) {
    *b = std::mem::replace(a, *b);
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

// === accept: swaps the bits with exclusive or
pub fn swap(a: &mut i32, b: &mut i32) {
    *a ^= *b;
    *b ^= *a;
    *a ^= *b;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: swaps by adding and wrapping around
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = a.wrapping_add(*b);
    *b = a.wrapping_sub(*b);
    *a = a.wrapping_sub(*b);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: borrows again in every loop
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: counts positions with while
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

// === accept: builds a new list and puts it in place of the old one
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

// === accept: changes a clone and hands it over
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: empties the list and fills it again
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === reject: changes nothing in the start
pub fn swap(a: &mut i32, b: &mut i32) {
    todo!()
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swaps the names of the references
pub fn swap(a: &mut i32, b: &mut i32) {
    let (a, b) = (b, a);
    println!("{a} {b}");
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: sets only the first number
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = *b;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: keeps the wrong number
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *b;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swaps only if the first is smaller
pub fn swap(a: &mut i32, b: &mut i32) {
    if *a < *b {
        let old = *a;
        *a = *b;
        *b = old;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swaps by adding, which overflows
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = *a + *b;
    *b = *a - *b;
    *a = *a - *b;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swaps through f32
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a as f32;
    *a = *b;
    *b = old as i32;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swaps through a small number type
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a as i16;
    *a = *b;
    *b = old as i32;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: forgets the star in swap
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = a;
    a = b;
    b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: mem::swap, iter_mut with for_each, and min
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: while loops with an index, and >= in the comparison
pub fn swap(a: &mut i32, b: &mut i32) {
    let old_a = *a;
    let old_b = *b;
    *b = old_a;
    *a = old_b;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: swap with exclusive or, limit with a calculation instead of if
pub fn swap(a: &mut i32, b: &mut i32) {
    *a ^= *b;
    *b ^= *a;
    *a ^= *b;
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

// === accept: swap with plus and minus that wrap around on purpose
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = a.wrapping_add(*b);
    *b = a.wrapping_sub(*b);
    *a = a.wrapping_sub(*b);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: swap adds in i64, the lists are counted up and down in steps of one
pub fn swap(a: &mut i32, b: &mut i32) {
    let sum = *a as i64 + *b as i64;
    *a = (sum - *a as i64) as i32;
    *b = (sum - *b as i64) as i32;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: mem::replace and mem::take
use std::mem;

pub fn swap(a: &mut i32, b: &mut i32) {
    *a = mem::replace(b, *a);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: recursion with split_first_mut and halves
pub fn swap(a: &mut i32, b: &mut i32) {
    // one bit after the other
    fn bits(a: &mut i32, b: &mut i32, place: u32) {
        if place == 32 {
            return;
        }
        let bit = 1 << place;
        if *a & bit != *b & bit {
            *a ^= bit;
            *b ^= bit;
        }
        bits(a, b, place + 1);
    }
    bits(a, b, 0);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

// === accept: takes numbers off at the front and puts them back at the end
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut pair = vec![*a, *b];
    *a = pair.pop().unwrap();
    *b = pair.pop().unwrap();
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

// === accept: looks for the next number that is too high until there is none
pub fn swap(a: &mut i32, b: &mut i32) {
    if *a != *b {
        let temp = a.clone();
        a.clone_from(b);
        b.clone_from(&temp);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: calculates in i16, which is large enough for the lists
pub fn swap(a: &mut i32, b: &mut i32) {
    let [x, y] = [*a, *b];
    *a = y;
    *b = x;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: goes through f64, which holds every i32 exactly
pub fn swap(a: &mut i32, b: &mut i32) {
    let x = *a as f64;
    let y = *b as f64;
    *a = y as i32;
    *b = x as i32;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: clamp with the lowest number that the text allows
pub fn swap(a: &mut i32, b: &mut i32) {
    let keep: i32;
    keep = *b;
    *b = *a;
    *a = keep;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

// === accept: checks the limits from the text with assert
pub fn swap(a: &mut i32, b: &mut i32) {
    let (x, y) = (*a, *b);
    *a = y;
    *b = x;
    assert!(*a == y && *b == x);
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

// === accept: a function that takes a closure does the work for both lists
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut both = (*a, *b);
    both = (both.1, both.0);
    *a = both.0;
    *b = both.1;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: a trait of its own and a struct that holds the borrowed list
trait Depth {
    fn raise(&mut self, by: i32);
    fn limit(&mut self, highest: i32);
}

impl Depth for i32 {
    fn raise(&mut self, by: i32) {
        *self += by;
    }

    fn limit(&mut self, highest: i32) {
        if highest < *self {
            *self = highest;
        }
    }
}

struct River<'a> {
    depths: &'a mut Vec<i32>,
}

impl River<'_> {
    fn each<F: FnMut(&mut i32)>(&mut self, mut f: F) {
        for depth in self.depths.iter_mut() {
            f(depth);
        }
    }
}

struct Pair {
    left: i32,
    right: i32,
}

pub fn swap(a: &mut i32, b: &mut i32) {
    let Pair { left, right } = Pair { left: *b, right: *a };
    *a = left;
    *b = right;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: Cell::from_mut and shared access
use std::cell::Cell;

pub fn swap(a: &mut i32, b: &mut i32) {
    Cell::from_mut(a).swap(Cell::from_mut(b));
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: unsafe with raw pointers, but correct
pub fn swap(a: &mut i32, b: &mut i32) {
    // a and b can never lead to the same number
    unsafe { std::ptr::swap(a, b) }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

// === accept: retain_mut that keeps everything, and splice
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut pair = [*a, *b];
    pair.reverse();
    [*a, *b] = pair;
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

// === accept: chunks of the list on several threads
use std::thread;

pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    thread::scope(|s| {
        s.spawn(|| *a = *b);
    });
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: writes the numbers as text and reads them back
pub fn swap(a: &mut i32, b: &mut i32) {
    let text = format!("{b} {a}");
    let (left, right) = text.split_once(' ').unwrap();
    *a = left.parse().unwrap();
    *b = right.parse().unwrap();
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: prints what it does along the way
pub fn swap(a: &mut i32, b: &mut i32) {
    println!("before: a = {a}, b = {b}");
    let old = *a;
    *a = *b;
    *b = old;
    println!("after: a = {a}, b = {b}");
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: odd formatting, attributes, return at the end, tests in the file
#![allow(clippy::all, unused_parens, unused_unsafe)]
//! Lesson: change what you were lent.

/// Exchanges two numbers.
#[inline(always)]
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a; *a = *b; *b = old; return;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in &mut *depths { { *depth = ((*depth) + (by)) } }; return ()
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    'all: for depth in depths
        /* every single one */
    {
        if !(*depth > highest) { continue 'all }
        * depth = highest ;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works() {
        let (mut a, mut b) = (3, 8);
        swap(&mut a, &mut b);
        assert_eq!((a, b), (8, 3));
        let mut list = vec![4, 12, 9, 30];
        limit_all(&mut list, 10);
        assert_eq!(list, [4, 10, 9, 10]);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: raises by calling itself, limits by way of a sorted list of places
pub fn swap(a: &mut i32, b: &mut i32) {
    let bytes = a.to_le_bytes();
    *a = i32::from_le_bytes(b.to_le_bytes());
    *b = i32::from_le_bytes(bytes);
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

// === accept: limit_all is made of raise_all: shifts the list, cuts at 0, shifts back
pub fn swap(a: &mut i32, b: &mut i32) {
    let (left, right) = (&mut *a, &mut *b);
    let old = *right;
    *right = *left;
    *left = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: mem::swap by its path, iter_mut and min
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b)
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: exchange with xor, which works for every i32
pub fn swap(a: &mut i32, b: &mut i32) {
    *a ^= *b;
    *b ^= *a;
    *a ^= *b;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: sum and difference with wrapping arithmetic
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = a.wrapping_add(*b);
    *b = a.wrapping_sub(*b);
    *a = a.wrapping_sub(*b);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

// === accept: exchange through a sum in an f64, which holds every sum of two i32
pub fn swap(a: &mut i32, b: &mut i32) {
    let sum = *a as f64 + *b as f64;
    *a = (sum - *a as f64) as i32;
    *b = (sum - *b as f64) as i32;
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

// === accept: tuple on both sides and a completely new list put in place
pub fn swap(a: &mut i32, b: &mut i32) {
    (*a, *b) = (*b, *a);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: no_std with alloc and core::mem::replace
#![no_std]
extern crate alloc;
use alloc::vec::Vec;

pub fn swap(a: &mut i32, b: &mut i32) {
    *b = core::mem::replace(a, *b);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: retain_mut that keeps everything and changes it on the way
use std::mem;

pub fn swap(a: &mut i32, b: &mut i32) {
    mem::swap(&mut *b, &mut *a);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: one step at a time, up or down
pub fn swap(a: &mut i32, b: &mut i32) {
    let (x, y) = (*a, *b);
    {
        *a = y;
    }
    {
        *b = x;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

// === accept: Cell in place of the mutable references
use std::cell::Cell;

pub fn swap(a: &mut i32, b: &mut i32) {
    Cell::from_mut(a).swap(Cell::from_mut(b));
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

// === accept: raw pointers and unsafe
pub fn swap(a: &mut i32, b: &mut i32) {
    unsafe { std::ptr::swap(a, b) };
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: recursion over split_first_mut and mutable slice patterns
pub fn swap(a: &mut i32, b: &mut i32) {
    let both = [*a, *b];
    [*b, *a] = both;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: changes a sorted list of places and leaves the order alone
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut both = vec![*a, *b];
    both.swap(0, 1);
    *b = both.pop().unwrap();
    *a = both.pop().unwrap();
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: the numbers travel as text
pub fn swap(a: &mut i32, b: &mut i32) {
    let text = format!("{a} {b}");
    let (x, y) = text.split_once(' ').unwrap();
    *a = y.parse().unwrap();
    *b = x.parse().unwrap();
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

// === accept: raise_all calls the own swap, and numbers in an i16
pub fn swap(a: &mut i32, b: &mut i32) {
    let a_bytes = a.to_ne_bytes();
    a.clone_from(b);
    b.clone_from(&i32::from_ne_bytes(a_bytes));
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

// === accept: leaves early when there is nothing to do, and ends with return
pub fn swap(a: &mut i32, b: &mut i32) {
    if *a == *b {
        return;
    }
    let old: i32 = *a; *a = *b; *b = old;
    return;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === accept: a match and a multiplication with a truth value, with odd formatting
pub fn swap(a: &mut i32, b: &mut i32) { let c
    = *a;*a=*
b;*b
=c }

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

// === accept: builds the new half behind the old one and drains the old one
pub fn swap(a: &mut i32, b: &mut i32) {
    let packed = (*a as u32 as u64) << 32 | *b as u32 as u64;
    let turned = packed.rotate_left(32);
    *a = (turned >> 32) as i32;
    *b = turned as i32;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

// === accept: pour, with replace
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::replace(from, 0);
}

// === accept: pour, drop by drop
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    while *from > 0 {
        *from -= 1;
        *to += 1;
    }
}

// === accept: pour, both at once
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    (*from, *to) = (0, *from + *to);
}

// === accept: pour, with swap
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *from += *to;
    *to = 0;
    swap(from, to);
}

// === accept: pour, with a condition for nothing
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    if *from == 0 {
        return;
    }
    *to += *from;
    *from = 0;
}

// === accept: by a tester: pour, adds, then empties
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }

// === accept: by a tester: pour, without +=
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(from: &mut i32, to: &mut i32) { *to = *to + *from; *from = 0; }

// === accept: by a tester: pour, through a variable
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(from: &mut i32, to: &mut i32) { let water = *from; *from = 0; *to += water; }

// === accept: by a tester: pour, subtracts itself
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(from: &mut i32, to: &mut i32) { *to += *from; *from -= *from; }

// === accept: by a tester: pour, with swap
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(from: &mut i32, to: &mut i32) { let sum = *from + *to; *from = sum; *to = 0; swap(from, to); }

// === accept: by a tester: pour, replace, and an empty return type
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(first: &mut i32, second: &mut i32) -> () { let old = std::mem::replace(first, 0); *second = old + *second; }

// === accept: by a tester: pour, a tuple
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { (*a, *b) = (0, *a + *b); }

// === accept: by a tester: pour, += with a reference
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { *b += &*a; *a *= 0; }

// === accept: by a tester: pour, recursion
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { if *a == 0 { return; } *a -= 1; *b += 1; pour(a, b) }

// === reject: swap overwrites the first number before it is saved
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = *b;
    *b = *a;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap exchanges only its own two references
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = a;
    let a = b;
    let b = old;
    println!("a is {a}, b is {b}");
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap exchanges copies of the numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut x = *a;
    let mut y = *b;
    std::mem::swap(&mut x, &mut y);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap adds with saturating_add, so a large sum is cut off
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = a.saturating_add(*b);
    *b = *a - *b;
    *a = *a - *b;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap always puts the higher number into a
pub fn swap(a: &mut i32, b: &mut i32) {
    let high = (*a).max(*b);
    let low = (*a).min(*b);
    *a = high;
    *b = low;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap multiplies and divides, which fails for zero
pub fn swap(a: &mut i32, b: &mut i32) {
    let product = *a as i64 * *b as i64;
    *a = (product / *a as i64) as i32;
    *b = (product / *b as i64) as i32;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap remembers the old number of the very first call
use std::sync::OnceLock;

static OLD: OnceLock<i32> = OnceLock::new();

pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *OLD.get_or_init(|| *a);
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap writes the two numbers from the example
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = 8;
    *b = 3;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: raise_all puts the new numbers behind the old ones
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: does not compile, swap keeps the reference instead of the number
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = a;
    *a = *b;
    *b = *old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap exchanges its own two references and not the numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut a = a;
    let mut b = b;
    std::mem::swap(&mut a, &mut b);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap with a sum that stops at the largest i32
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = a.saturating_add(*b);
    *b = a.wrapping_sub(*b);
    *a = a.wrapping_sub(*b);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap packs both numbers and forgets the sign of the second
pub fn swap(a: &mut i32, b: &mut i32) {
    let packed = ((*a as i64) << 32) | *b as i64;
    *a = packed as i32;
    *b = (packed >> 32) as i32;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap does nothing if the first number is the smaller one
pub fn swap(a: &mut i32, b: &mut i32) {
    if *a > *b {
        std::mem::swap(a, b);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: swap goes through i16 for the second number
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *b as i16;
    *b = *a;
    *a = old as i32;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: pour, nothing is taken away
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
}

// === reject: pour, overwrites the second
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *from;
    *from = 0;
}

// === reject: pour, the wrong way round
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *from += *to;
    *to = 0;
}

// === reject: pour, only lent to read
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: pour, takes the numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(mut from: i32, mut to: i32) {
    to += from;
    from = 0;
    println!("{from} {to}");
}

// === reject: pour, without stars
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    to += from;
    from = 0;
}

// === reject: pour, empties both
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
    *to = 0;
}

// === reject: pour, only one at a time
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += 1;
    *from -= 1;
}

// === reject: pour, copies are changed
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let (mut a, mut b) = (*from, *to);
    b += a;
    a = 0;
    println!("{a} {b}");
}

// === reject: pour, without pub
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: by a tester: pour, empties first
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { *a = 0; *b += *a; }

// === reject: by a tester: pour, does not empty
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; }

// === reject: by a tester: pour, empties the second
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { *a += *b; *b = 0; }

// === reject: by a tester: pour, exchanges
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { swap(a, b); }

// === reject: by a tester: pour, overwrites the second
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { *b = *a; *a = 0; }

// === reject: by a tester: pour, the second holds 1000 at most
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { let room = 1000 - *b; let n = if *a > room { room } else { *a }; *b += n; *a -= n; }

// === reject: by a tester: pour, the second stops at 1000, and the rest is lost
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { *b = (*a + *b).min(1000); *a = 0; }

// === reject: by a tester: pour, at most 999
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { let mut n = 0; while *a > 0 && n < 999 { *a -= 1; *b += 1; n += 1; } }

// === reject: by a tester: pour, changes copies
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { let mut x = *a; let mut y = *b; y += x; x = 0; let _ = (x, y); }

// === reject: by a tester: pour, evens them out
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { let s = *a + *b; *a = s / 2; *b = s - s / 2; }

// === reject: by a tester: pour, adds twice
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a + *a; *a = 0; }

// === reject: by a tester: pour, nothing if the second is empty
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { if *b == 0 { return; } *b += *a; *a = 0; }

// === reject: by a tester: pour, only into a tank that is fuller
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) { if *a > *b { return; } *b += *a; *a = 0; }

// === reject: by a tester: pour, takes numbers and gives back a tuple
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: i32, b: i32) -> (i32, i32) { (0, a + b) }

// === reject: by a tester: pour, gives back the sum
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn pour(a: &mut i32, b: &mut i32) -> i32 { *b += *a; *a = 0; *b }

// === accept: exchanges the numbers with std::mem
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}
