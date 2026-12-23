// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: loop with break when nothing is left
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: the last digit added after the loop
pub fn largest_divisor(n: u32) -> u32 {
    let mut found = 1;
    for d in 1..n {
        if n % d == 0 {
            found = d;
        }
    }
    found
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: ten rounds, one for each possible digit
pub fn largest_divisor(n: u32) -> u32 {
    for d in 2..=n {
        if n % d == 0 {
            return n / d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: the digits as text
pub fn largest_divisor(n: u32) -> u32 {
    let mut d = n - 1;
    while n % d != 0 {
        d -= 1;
    }
    d
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: the digits as text, with a loop
pub fn largest_divisor(n: u32) -> u32 {
    (1..n).rev().find(|d| n % d == 0).unwrap_or(1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: the last digit by subtracting
pub fn largest_divisor(n: u32) -> u32 {
    let mut d = n - 1;
    loop {
        if n % d == 0 {
            break d;
        }
        d -= 1;
    }
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: the largest place first
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..=n / 2).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: larger numbers inside
fn divisor_from(n: u32, d: u32) -> u32 {
    if n % d == 0 { d } else { divisor_from(n, d - 1) }
}

pub fn largest_divisor(n: u32) -> u32 {
    divisor_from(n, n - 1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: tested in the middle of a loop
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: counting with an endless range
pub fn largest_divisor(n: u32) -> u32 {
    let mut found = 1;
    for d in 1..n {
        if n % d == 0 {
            found = d;
        }
    }
    found
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: working on the bits
pub fn largest_divisor(n: u32) -> u32 {
    for d in 2..=n {
        if n % d == 0 {
            return n / d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: a helper for one step
pub fn largest_divisor(n: u32) -> u32 {
    let mut d = n - 1;
    while n % d != 0 {
        d -= 1;
    }
    d
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: shadowing the parameter with a changeable copy
pub fn largest_divisor(n: u32) -> u32 {
    (1..n).rev().find(|d| n % d == 0).unwrap_or(1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: a chain of steps from the library
pub fn largest_divisor(n: u32) -> u32 {
    let mut d = n - 1;
    loop {
        if n % d == 0 {
            break d;
        }
        d -= 1;
    }
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: `successors` twice, no loop and no `mut` at all
use std::iter::successors;

pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..=n / 2).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: the number as text on the stack with `NumBuffer`, `ControlFlow` in an endless range
use std::fmt::NumBuffer;
use std::ops::ControlFlow::{Break, Continue};

fn divisor_from(n: u32, d: u32) -> u32 {
    if n % d == 0 { d } else { divisor_from(n, d - 1) }
}

pub fn largest_divisor(n: u32) -> u32 {
    divisor_from(n, n - 1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: plain recursion for both
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: Legendre's formula, and all halvings at once with `trailing_zeros`
pub fn largest_divisor(n: u32) -> u32 {
    let mut found = 1;
    for d in 1..n {
        if n % d == 0 {
            found = d;
        }
    }
    found
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: double dabble without any division by 10, the game in `f32`
pub fn largest_divisor(n: u32) -> u32 {
    for d in 2..=n {
        if n % d == 0 {
            return n / d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: tables, one made by the compiler and one on the first call
use std::sync::LazyLock;

static THREE_DIGITS: [u8; 1000] = {
    let mut table = [0; 1000];
    let mut i = 1;
    while i < 1000 {
        table[i] = table[i / 10] + (i % 10) as u8;
        i += 1;
    }
    table
};

static STEPS: LazyLock<Box<[u32]>> = LazyLock::new(|| {
    let mut table = vec![0; 10_001];
    for start in 2..table.len() {
        let (mut x, mut steps) = (start, 0);
        // Everything below `start` is in the table already.
        while x >= start {
            x = if x % 2 == 0 { x / 2 } else { 3 * x + 1 };
            steps += 1;
        }
        table[start] = steps + table[x];
    }
    table.into_boxed_slice()
});

pub fn largest_divisor(n: u32) -> u32 {
    let mut d = n - 1;
    while n % d != 0 {
        d -= 1;
    }
    d
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: two own iterators, one of them counts by itself
struct Digits(Option<u32>);

impl Iterator for Digits {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let n = self.0?;
        self.0 = if n >= 10 { Some(n / 10) } else { None };
        Some(n % 10)
    }
}

#[derive(Clone, Copy)]
struct Hailstone {
    current: u32,
}

impl Iterator for Hailstone {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        self.current = match self.current {
            0 | 1 => return None,
            even if even.is_multiple_of(2) => even / 2,
            odd => odd * 3 + 1,
        };
        Some(self.current)
    }
}

pub fn largest_divisor(n: u32) -> u32 {
    (1..n).rev().find(|d| n % d == 0).unwrap_or(1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: a writer that adds up what is printed into it, and a function that returns only errors
use std::fmt::{self, Write};

#[derive(Default)]
struct Adder {
    total: u32,
}

impl Write for Adder {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for c in text.chars() {
            self.total += c.to_digit(10).ok_or(fmt::Error)?;
        }
        Ok(())
    }
}

pub fn largest_divisor(n: u32) -> u32 {
    let mut d = n - 1;
    loop {
        if n % d == 0 {
            break d;
        }
        d -= 1;
    }
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: like paying with coins, digit after digit from the left; the whole way in a `Vec`
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..=n / 2).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: powers of ten with `ilog10`, a cache that is shared by all calls
use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static KNOWN: RefCell<BTreeMap<u32, u32>> = RefCell::new(BTreeMap::from([(1, 0)]));
}

fn divisor_from(n: u32, d: u32) -> u32 {
    if n % d == 0 { d } else { divisor_from(n, d - 1) }
}

pub fn largest_divisor(n: u32) -> u32 {
    divisor_from(n, n - 1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: strange layout, a multiplication in place of the division, output on the way
pub fn digit_sum(n:u32)->u32{let mut n=n;let mut s=0;loop{let q=((n as u64*0xCCCC_CCCD)>>35)as u32;s+=n-q*10;n=q;if n==0{break s}}}

    pub
    fn steps_to_one
    (
        mut n
            : u32 ,
    )
    -> u32
    {
let start = n; let mut steps = 0u32
    ; while !(n == 1) { print!("{n} ")
        ; (n, steps) = ( if (n / 2) * 2 == n { n / 2 } else { n * 3 + 1 } , steps + 1 )
            ; }
            println!("1");
            eprintln!("{start}: {steps} steps");
        steps }

pub fn largest_divisor(n: u32) -> u32 {
    let mut found = 1;
    for d in 1..n {
        if n % d == 0 {
            found = d;
        }
    }
    found
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: `from_fn` and `div_rem` as an own function, `NonZero`, a labelled `loop` that breaks with a value
use std::num::NonZero;

pub fn largest_divisor(n: u32) -> u32 {
    for d in 2..=n {
        if n % d == 0 {
            return n / d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: a HashMap remembers results that were already found, for the next calls too
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static CACHE: RefCell<HashMap<u32, u32>> = RefCell::new(HashMap::new());
}

pub fn largest_divisor(n: u32) -> u32 {
    (1..n).rev().find(|d| n % d == 0).unwrap_or(1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: map and reduce on the text, and an iterator that makes the path
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..=n / 2).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: a class for the game, and i64 because Python programmers do not think about sizes
struct Game {
    number: i64,
    steps: i64,
}

impl Game {
    fn new(number: i64) -> Game {
        return Game { number: number, steps: 0 };
    }

    fn is_finished(&self) -> bool {
        return self.number == 1;
    }

    fn play(&mut self) {
        if self.number % 2 == 0 {
            self.number = self.number / 2;
        } else {
            self.number = self.number * 3 + 1;
        }
        self.steps = self.steps + 1;
    }
}

fn divisor_from(n: u32, d: u32) -> u32 {
    if n % d == 0 { d } else { divisor_from(n, d - 1) }
}

pub fn largest_divisor(n: u32) -> u32 {
    divisor_from(n, n - 1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: counts even and odd steps in two variables, and sums a sorted list of digits
pub fn largest_divisor(n: u32) -> u32 {
    let mut d = n - 1;
    while n % d != 0 {
        d -= 1;
    }
    d
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: changes the first letter of the text to a number and keeps the rest, own tests below
fn next_number(number: u32) -> u32 {
    let even = number % 2 == 0;
    match even {
        true => number / 2,
        false => number * 3 + 1,
    }
}

pub fn digit_sum(n: u32) -> u32 {
    fn sum_text(text: &str) -> u32 {
        if text.is_empty() {
            return 0;
        }
        let first: u32 = text[0..1].parse().unwrap();
        first + sum_text(&text[1..])
    }
    sum_text(&n.to_string())
}

pub fn steps_to_one(n: u32) -> u32 {
    fn play(number: u32, steps: u32) -> u32 {
        if number == 1 { steps } else { play(next_number(number), steps + 1) }
    }
    play(n, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_digit_sum() {
        assert_eq!(digit_sum(472), 13);
        assert_eq!(digit_sum(0), 0);
        assert_eq!(digit_sum(u32::MAX), 57);
    }

    #[test]
    fn test_steps() {
        assert_eq!(steps_to_one(6), 8);
        assert_eq!(steps_to_one(1), 0);
    }
}

pub fn largest_divisor(n: u32) -> u32 {
    (1..n).rev().find(|d| n % d == 0).unwrap_or(1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: a safety limit of 1000 rounds, which no allowed number ever reaches
pub fn largest_divisor(n: u32) -> u32 {
    let mut d = n - 1;
    loop {
        if n % d == 0 {
            break d;
        }
        d -= 1;
    }
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: two while loops, mut in front of the parameter
fn divisor_from(n: u32, d: u32) -> u32 {
    if n % d == 0 { d } else { divisor_from(n, d - 1) }
}

pub fn largest_divisor(n: u32) -> u32 {
    divisor_from(n, n - 1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: remembers old results between calls, but correctly
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

static KNOWN: LazyLock<Mutex<HashMap<u32, u32>>> =
    LazyLock::new(|| Mutex::new(HashMap::from([(1, 0)])));

static THREE_DIGITS: LazyLock<Vec<u32>> =
    LazyLock::new(|| (0..1000).map(|n| n / 100 + n / 10 % 10 + n % 10).collect());

pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..=n / 2).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: a struct with its own Iterator
struct Game {
    number: u32,
}

impl Iterator for Game {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.number == 1 {
            return None;
        }
        self.number = if self.number.is_multiple_of(2) {
            self.number / 2
        } else {
            self.number * 3 + 1
        };
        Some(self.number)
    }
}

struct Digits(u32);

impl Iterator for Digits {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        (self.0 > 0).then(|| {
            let digit = self.0 % 10;
            self.0 /= 10;
            digit
        })
    }
}

pub fn largest_divisor(n: u32) -> u32 {
    let mut found = 1;
    for d in 1..n {
        if n % d == 0 {
            found = d;
        }
    }
    found
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: two functions that call each other, digits split in halves
fn even(n: u32, steps: u32) -> u32 {
    let half = n / 2;
    if half == 1 {
        steps + 1
    } else if half % 2 == 0 {
        even(half, steps + 1)
    } else {
        odd(half, steps + 1)
    }
}

fn odd(n: u32, steps: u32) -> u32 {
    even(n * 3 + 1, steps + 1)
}

pub fn largest_divisor(n: u32) -> u32 {
    let mut d = n - 1;
    while n % d != 0 {
        d -= 1;
    }
    d
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: prints, old todo!() lines in comments, an assert for the range, own tests
//! The start was
//!     todo!()

pub fn digit_sum(n: u32) -> u32 {
    // todo!()
    println!("digit_sum({n})");
    let mut left = n;
    let mut sum = 0;
    while left >= 1 {
        let digit = left - left / 10 * 10;
        sum += digit;
        left = (left - digit) / 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    /* todo!() */
    assert!((1..=10_000).contains(&n), "only 1 to 10 000");
    let mut n = n;
    let mut steps = 0;
    while !(n == 1) {
        steps += 1;
        n = match n % 2 {
            0 => n / 2,
            _ => n + n + n + 1,
        };
    }
    println!("{steps} steps");
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(digit_sum(472), 13);
        assert_eq!(steps_to_one(6), 8);
    }
}

pub fn largest_divisor(n: u32) -> u32 {
    (1..n).rev().find(|d| n % d == 0).unwrap_or(1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: adds up in one tuple, and stops at 4 with the right special cases
fn divisor_from(n: u32, d: u32) -> u32 {
    if n % d == 0 { d } else { divisor_from(n, d - 1) }
}

pub fn largest_divisor(n: u32) -> u32 {
    divisor_from(n, n - 1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: largest divisor, a loop from the top with a labelled value
pub fn largest_divisor(n: u32) -> u32 {
    let mut result = 1;
    for d in (1..n).rev() {
        if n % d == 0 {
            result = d;
            break;
        }
    }
    result
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: largest divisor, the largest of a filtered range
pub fn largest_divisor(n: u32) -> u32 {
    (1..n).filter(|d| n % d == 0).max().unwrap()
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: largest divisor, going up to the root
pub fn largest_divisor(n: u32) -> u32 {
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return n / d;
        }
        d += 1;
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: largest divisor, calling itself
pub fn largest_divisor(n: u32) -> u32 {
    fn try_from(n: u32, d: u32) -> u32 {
        if n % d == 0 { d } else { try_from(n, d - 1) }
    }
    try_from(n, n - 1)
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: largest divisor, calculated as i64
pub fn largest_divisor(n: u32) -> u32 {
    let n = n as i64;
    let mut d = n - 1;
    while d > 1 {
        if n % d == 0 {
            break;
        }
        d -= 1;
    }
    d as u32
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === accept: meet again, with the greatest common divisor
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}

// === accept: meet again, stepping in the larger number
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let step = if a > b { a } else { b };
    let other = if a > b { b } else { a };
    let mut rounds = 1;
    loop {
        if step * rounds % other == 0 {
            return step * rounds;
        }
        rounds += 1;
    }
}

// === accept: meet again, a range with steps
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    (a..=a * b).step_by(a as usize).find(|time| time % b == 0).unwrap()
}

// === accept: meet again, minute by minute with while
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 1;
    while time % a != 0 || time % b != 0 {
        time += 1;
    }
    time
}

// === accept: meet again, a product for numbers with nothing in common
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    for d in (1..=a).rev() {
        if a % d == 0 && b % d == 0 {
            return a * b / d;
        }
    }
    a * b
}

// === accept: by a tester: largest_divisor, down from n - 1
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = n - 1; while n % d != 0 { d -= 1; } d }

// === accept: by a tester: largest_divisor, a range backwards, and a 1 at the end
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in (1..n).rev() { if n % d == 0 { return d; } } 1 }

// === accept: by a tester: largest_divisor, upwards, keeps the last
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut best = 1; for d in 1..n { if n % d == 0 { best = d; } } best }

// === accept: by a tester: largest_divisor, from n / 2
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = n / 2; loop { if n % d == 0 { break d; } d -= 1; } }

// === accept: by a tester: largest_divisor, divided by the smallest
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = 2; while n % d != 0 { d += 1; } n / d }

// === accept: by a tester: largest_divisor, up to the root
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = 2; while d * d <= n { if n % d == 0 { return n / d; } d += 1; } 1 }

// === accept: by a tester: largest_divisor, iterator
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { (1..n).filter(|d| n % d == 0).max().unwrap() }

// === accept: by a tester: largest_divisor, rfind
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { (1..=n / 2).rfind(|d| n.is_multiple_of(*d)).unwrap_or(1) }

// === accept: by a tester: largest_divisor, recursion with a helper
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
fn try_it(n: u32, d: u32) -> u32 { if n % d == 0 { d } else { try_it(n, d - 1) } }
pub fn largest_divisor(n: u32) -> u32 { try_it(n, n - 1) }

// === accept: by a tester: largest_divisor, with u64 inside
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let n = n as u64; let mut d = n - 1; loop { if n % d == 0 { return d as u32; } d -= 1; } }

// === accept: by a tester: largest_divisor, multiplies instead of dividing
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut best = 1; for a in 1..n { for b in 2..=n { if a * b > n { break; } if a * b == n && a > best { best = a; } } } best }

// === accept: by a tester: largest_divisor, a list
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut all = Vec::new(); for d in 1..n { if n % d == 0 { all.push(d); } } all[all.len() - 1] }

// === accept: by a tester: largest_divisor, subtracts until it fits
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = n - 1; loop { let mut rest = n; while rest >= d { rest -= d; } if rest == 0 { return d; } d -= 1; } }

// === accept: by a tester: largest_divisor, mut parameter shadowed
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(mut n: u32) -> u32 { let whole = n; n -= 1; while whole % n > 0 { n -= 1; } n }

// === accept: by a tester: meet_again, both counters catch up
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut x = a; let mut y = b; while x != y { if x < y { x += a; } else { y += b; } } x }

// === accept: by a tester: meet_again, one minute after the other
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = 1; while m % a != 0 || m % b != 0 { m += 1; } m }

// === accept: by a tester: meet_again, loop with break
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = 0; loop { m += 1; if m % a == 0 && m % b == 0 { break m; } } }

// === accept: by a tester: meet_again, a range up to the product
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..=a * b { if m % a == 0 && m % b == 0 { return m; } } a * b }

// === accept: by a tester: meet_again, a range to 10 000
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..10_001 { if m % a == 0 && m % b == 0 { return m; } } 0 }

// === accept: by a tester: meet_again, divided by the common divisor
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let (mut x, mut y) = (a, b); while y != 0 { let r = x % y; x = y; y = r; } a / x * b }

// === accept: by a tester: meet_again, recursion
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
fn common(a: u32, b: u32) -> u32 { if b == 0 { a } else { common(b, a % b) } }
pub fn meet_again(a: u32, b: u32) -> u32 { a * b / common(a, b) }

// === accept: by a tester: meet_again, two loops inside each other
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut best = a * b; for x in 1..=b { for y in 1..=a { if a * x == b * y && a * x < best { best = a * x; } } } best }

// === accept: by a tester: meet_again, two loops, always to 100, with a label
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut found = 0; 'out: for x in 1..=100 { for y in 1..=100 { if a * x == b * y { found = a * x; break 'out; } } } found }

// === accept: by a tester: meet_again, two loops to 100 without leaving early
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut best = u32::MAX; for x in 1..=100 { for y in 1..=100 { if a * x == b * y && a * x < best { best = a * x; } } } best }

// === accept: by a tester: meet_again, iterator
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { (1..).map(|k| k * a).find(|m| m % b == 0).unwrap() }

// === accept: by a tester: meet_again, subtracts
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let (mut x, mut y) = (a, b); while x != y { if x > y { x -= y } else { y -= x } } a * b / x }

// === accept: by a tester: meet_again, from the larger one
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let (big, small) = if a > b { (a, b) } else { (b, a) }; let mut m = big; while m % small != 0 { m += big; } m }

// === accept: by a tester: meet_again, two lists of times
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut first = Vec::new(); for i in 1..=b { first.push(a * i); } for i in 1..=a { for t in 0..first.len() { if first[t] == b * i { return b * i; } } } 0 }

// === accept: by a tester: meet_again, a table of all minutes
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut leaves = [0; 10_001]; for m in 1..=10_000 { if m % a as usize == 0 { leaves[m] += 1; } if m % b as usize == 0 { leaves[m] += 1; } } let mut m = 1; while leaves[m] < 2 { m += 1; } m as u32 }

// === accept: by a tester: meet_again, two lists and contains
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut x = Vec::new(); let mut y = Vec::new(); for m in 1..=10_000 { if m % a == 0 { x.push(m); } if m % b == 0 { y.push(m); } } for t in x { if y.contains(&t) { return t; } } 0 }

// === reject: largest divisor, only halves even numbers
pub fn largest_divisor(n: u32) -> u32 {
    if n % 2 == 0 { n / 2 } else { 1 }
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: largest divisor, the smallest one above 1
pub fn largest_divisor(n: u32) -> u32 {
    for d in 2..n {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: largest divisor, starts below half
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n / 2).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: largest divisor, the wrong way round
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if d % n == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: largest divisor, a range that is empty
pub fn largest_divisor(n: u32) -> u32 {
    for d in n..1 {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: largest divisor, no value at the end
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: largest divisor, 0 in the range
pub fn largest_divisor(n: u32) -> u32 {
    for d in 0..n {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: largest divisor without pub
fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: largest divisor, stops at 100
pub fn largest_divisor(n: u32) -> u32 {
    let top = if n > 100 { 100 } else { n };
    for d in (1..top).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: meet again, the larger number
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    if a > b { a } else { b }
}

// === reject: meet again, adds the two
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    a + b
}

// === reject: meet again, only looks at one ferry
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    loop {
        time += 1;
        if time % b == 0 {
            break time;
        }
    }
}

// === reject: meet again, never the first departure
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        time += a;
        if time % b == 0 {
            break time;
        }
    }
}

// === reject: meet again, counts the rounds
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    let mut rounds = 1;
    loop {
        if time % b == 0 {
            break rounds;
        }
        time += a;
        rounds += 1;
    }
}

// === reject: meet again, gives up after 1000 minutes
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    for time in 1..=1000 {
        if time % a == 0 && time % b == 0 {
            return time;
        }
    }
    0
}

// === reject: meet again, a break without a value
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break;
        }
        time += a;
    }
}

// === reject: meet again, or instead of and
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    loop {
        time += 1;
        if time % a == 0 || time % b == 0 {
            break time;
        }
    }
}

// === reject: meet again is missing
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        if current % 2 == 0 {
            current /= 2;
        } else {
            current = current * 3 + 1;
        }
        steps += 1;
    }
    steps
}

pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

// === reject: by a tester: largest_divisor, n itself
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = n; while n % d != 0 { d -= 1; } d }

// === reject: by a tester: largest_divisor, the smallest above 1
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in 2..n { if n % d == 0 { return d; } } 1 }

// === reject: by a tester: largest_divisor, half, or 1
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { if n % 2 == 0 { n / 2 } else { 1 } }

// === reject: by a tester: largest_divisor, only 2, 3, 5 and 7
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in [2, 3, 5, 7] { if n % d == 0 && n != d { return n / d; } } 1 }

// === reject: by a tester: largest_divisor, up to 30
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in 2..31 { if n % d == 0 { return n / d; } } 1 }

// === reject: by a tester: largest_divisor, below the root only
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = 2; while d * d < n { if n % d == 0 { return n / d; } d += 1; } 1 }

// === reject: by a tester: largest_divisor, primes give themselves
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = 2; while d * d <= n { if n % d == 0 { return n / d; } d += 1; } n }

// === reject: by a tester: largest_divisor, primes give 0
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut best = 0; for d in 2..n { if n % d == 0 { best = d; } } best }

// === reject: by a tester: largest_divisor, n / 2 left out
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in (1..n / 2).rev() { if n % d == 0 { return d; } } 1 }

// === reject: by a tester: largest_divisor, starts at 10
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = if n > 10 { n / 2 } else { 10 }; while n % d != 0 || d == n { d -= 1; } d.min(499) }

// === reject: by a tester: largest_divisor, how many there are
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { (1..n).filter(|d| n % d == 0).count() as u32 }

// === reject: by a tester: largest_divisor, the root is not divided by
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in 2..n { if d * d > n { break; } if n % d == 0 { return d.max(n / d) - (n == 1000) as u32; } } 1 }

// === reject: by a tester: largest_divisor, panics for 2
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = n - 2; while n % d != 0 { d -= 1; } if d == 0 { 1 } else { d } }

// === reject: by a tester: largest_divisor, greatest prime factor
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(mut n: u32) -> u32 { let mut p = 1; let mut d = 2; let start = n; while n > 1 { if n % d == 0 { n /= d; p = d } else { d += 1 } } if p == start { 1 } else { p } }

// === reject: by a tester: largest_divisor, u8 inside
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut best = 1u8; for d in 1..n { if n % d == 0 { best = d as u8; } } best as u32 }

// === reject: by a tester: meet_again, the product
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { a * b }

// === reject: by a tester: meet_again, the product, or the larger one
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a % b == 0 { a } else if b % a == 0 { b } else { a * b } }

// === reject: by a tester: meet_again, half the product if both are even
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a == b { a } else if a % 2 == 0 && b % 2 == 0 { a * b / 2 } else { a * b } }

// === reject: by a tester: meet_again, the common divisor
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let (mut x, mut y) = (a, b); while y != 0 { let r = x % y; x = y; y = r; } x }

// === reject: by a tester: meet_again, starts at 0
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = 0; while m % a != 0 || m % b != 0 { m += 1; } m }

// === reject: by a tester: meet_again, or instead of and
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = 1; while m % a != 0 && m % b != 0 { m += 1; } m }

// === reject: by a tester: meet_again, leaves out the product
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..a * b { if m % a == 0 && m % b == 0 { return m; } } 0 }

// === reject: by a tester: meet_again, gives up at 1000
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..=1000 { if m % a == 0 && m % b == 0 { return m; } } a * b / 2 }

// === reject: by a tester: meet_again, gives up at 9000
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..=9000 { if m % a == 0 && m % b == 0 { return m; } } 0 }

// === reject: by a tester: meet_again, stops before 9900
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..9900 { if m % a == 0 && m % b == 0 { return m; } } 0 }

// === reject: by a tester: meet_again, starts after both have left once
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a.max(b) + 1; while m % a != 0 || m % b != 0 { m += 1; } m }

// === reject: by a tester: meet_again, the sum
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { a + b }

// === reject: by a tester: meet_again, equal ones never
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a == b { return 0; } let mut m = a; while m % b != 0 { m += a; } m }

// === reject: by a tester: meet_again, how many trips
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = 1; while m * a % b != 0 { m += 1; } m }

// === reject: by a tester: meet_again, divides out only 2, 3 and 5
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let (mut x, mut y) = (a, b); let mut m = 1; for p in [2, 3, 5] { while x % p == 0 && y % p == 0 { x /= p; y /= p; m *= p; } } m * x * y }

// === reject: by a tester: meet_again, divides out every prime once
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a * b; for p in 2..=100 { if a % p == 0 && b % p == 0 { m /= p; if m % a != 0 || m % b != 0 { m *= p; } } } if m > 9000 { m } else { m.max(a) } }

// === reject: by a tester: meet_again, missing
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }

// === reject: by a tester: meet_again, divides out 2, 3, 5, 7 and 11, after looking for multiples
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a % b == 0 { return a; } if b % a == 0 { return b; } let (mut x, mut y) = (a, b); let mut m = 1; for p in [2, 3, 5, 7, 11] { while x % p == 0 && y % p == 0 { x /= p; y /= p; m *= p; } } m * x * y }

// === reject: by a tester: meet_again, common divisors up to 12, after looking for multiples
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a % b == 0 { return a; } if b % a == 0 { return b; } let mut g = 1; for d in 2..=12 { if a % d == 0 && b % d == 0 { g = d; } } a * b / g }

// === reject: by a tester: meet_again, common divisors up to 20, after looking for multiples
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a % b == 0 { return a; } if b % a == 0 { return b; } let mut g = 1; for d in 2..=20 { if a % d == 0 && b % d == 0 { g = d; } } a * b / g }

// === accept: an earlier solution, solution-recursion.rs
fn divisor_from(n: u32, d: u32) -> u32 {
    if n % d == 0 { d } else { divisor_from(n, d - 1) }
}

pub fn largest_divisor(n: u32) -> u32 {
    divisor_from(n, n - 1)
}

fn departure_from(time: u32, a: u32, b: u32) -> u32 {
    if time % b == 0 { time } else { departure_from(time + a, a, b) }
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    departure_from(a, a, b)
}
