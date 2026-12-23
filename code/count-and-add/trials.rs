// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: loop with break when nothing is left
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    loop {
        if rest == 0 {
            break;
        }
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
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest >= 10 {
        sum += rest % 10;
        rest = rest / 10;
    }
    sum + rest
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
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    for _ in 0..10 {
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
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().chars().map(|c| c.to_digit(10).unwrap()).sum()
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
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    for c in format!("{n}").chars() {
        sum += c as u32 - '0' as u32;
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
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest != 0 {
        let shorter = rest / 10;
        sum += rest - shorter * 10;
        rest = shorter;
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
pub fn digit_sum(n: u32) -> u32 {
    let mut place = 1_000_000_000;
    let mut rest = n;
    let mut sum = 0;
    while place > 0 {
        sum += rest / place;
        rest %= place;
        place /= 10;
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
    let mut current = n as u64;
    let mut steps = 0;
    while current > 1 {
        current = if current % 2 == 0 { current / 2 } else { 3 * current + 1 };
        steps += 1;
    }
    steps
}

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
    loop {
        if current == 1 {
            return steps;
        }
        steps += 1;
        if current % 2 == 1 {
            current = current * 3 + 1;
        } else {
            current /= 2;
        }
    }
}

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
    for steps in 0.. {
        if current == 1 {
            return steps;
        }
        current = if current % 2 == 0 { current / 2 } else { current * 3 + 1 };
    }
    unreachable!()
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

// === accept: working on the bits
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
        if current & 1 == 0 {
            current >>= 1;
        } else {
            current += (current << 1) + 1;
        }
        steps += 1;
    }
    steps
}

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
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

fn next(n: u32) -> u32 {
    if n % 2 == 0 { n / 2 } else { n * 3 + 1 }
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        current = next(current);
        steps += 1;
    }
    steps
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

// === accept: shadowing the parameter with a changeable copy
pub fn digit_sum(n: u32) -> u32 {
    let mut n = n;
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = match n % 2 {
            0 => n / 2,
            _ => 3 * n + 1,
        };
        steps += 1;
    }
    steps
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

// === accept: a chain of steps from the library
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
    std::iter::successors(Some(n), |&k| if k == 1 { None } else if k % 2 == 0 { Some(k / 2) } else { Some(k * 3 + 1) }).count() as u32 - 1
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
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: `successors` twice, no loop and no `mut` at all
use std::iter::successors;

pub fn digit_sum(n: u32) -> u32 {
    successors(Some(n), |rest| rest.checked_div(10).filter(|&rest| rest > 0))
        .map(|rest| rest % 10)
        .sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    successors(Some(n), |&n| match n {
        1 => None,
        n if n.is_multiple_of(2) => Some(n / 2),
        n => Some(3 * n + 1),
    })
    .skip(1)
    .fold(0, |steps, _| steps + 1)
}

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

pub fn digit_sum(n: u32) -> u32 {
    n.format_into(&mut NumBuffer::new())
        .bytes()
        .map(|b| u32::from(b - b'0'))
        .sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let result = (0..).try_fold(n, |x, step| match x {
        1 => Break(step),
        x if x & 1 == 0 => Continue(x >> 1),
        x => Continue(x + (x << 1 | 1)),
    });
    let Break(steps) = result else { unreachable!("every number up to 10 000 arrives at 1") };
    steps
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

// === accept: plain recursion for both
pub fn digit_sum(n: u32) -> u32 {
    if n < 10 { n } else { digit_sum(n / 10) + n % 10 }
}

pub fn steps_to_one(n: u32) -> u32 {
    match (n, n % 2) {
        (1, _) => 0,
        (_, 0) => 1 + steps_to_one(n / 2),
        _ => 1 + steps_to_one(3 * n + 1),
    }
}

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
pub fn digit_sum(n: u32) -> u32 {
    // n minus 9 times (n/10 + n/100 + n/1000 + ...) is the sum of the digits.
    let mut quotients = 0;
    let mut rest = n / 10;
    while rest > 0 {
        quotients += rest;
        rest /= 10;
    }
    n - 9 * quotients
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut steps = n.trailing_zeros();
    let mut n = n >> steps;
    while n != 1 {
        n = 3 * n + 1;
        let halvings = n.trailing_zeros();
        n >>= halvings;
        steps += 1 + halvings;
    }
    steps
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
pub fn digit_sum(n: u32) -> u32 {
    let mut bcd = 0_u64;
    for bit in (0..u32::BITS).rev() {
        // Every decimal digit of 5 or more gets 3 extra, so that it carries when it is doubled.
        let carries = ((bcd + 0x33_3333_3333) & 0x88_8888_8888) >> 3;
        bcd = (bcd + 3 * carries) << 1 | u64::from(n >> bit & 1);
    }
    bcd.to_ne_bytes().into_iter().map(|pair| u32::from((pair >> 4) + (pair & 0xF))).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    // Looks dangerous above 2^24, but the numbers up there are even, and f32 still has those.
    // The highest one from any start up to 10 000 is 27_114_424.
    let mut x = n as f32;
    let mut steps = 0;
    while x > 1.0 {
        x = if x % 2.0 == 0.0 { x * 0.5 } else { x.mul_add(3.0, 1.0) };
        steps += 1;
    }
    steps
}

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

pub fn digit_sum(n: u32) -> u32 {
    let part = |i: u32| u32::from(THREE_DIGITS[(i % 1000) as usize]);
    part(n) + part(n / 1_000) + part(n / 1_000_000) + part(n / 1_000_000_000)
}

pub fn steps_to_one(n: u32) -> u32 {
    STEPS[n as usize]
}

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

pub fn digit_sum(n: u32) -> u32 {
    Digits(Some(n)).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    Hailstone { current: n }.count().try_into().expect("a few hundred steps at most")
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

pub fn digit_sum(n: u32) -> u32 {
    let mut adder = Adder::default();
    write!(adder, "{n:012}").expect("only digits are written");
    adder.total
}

/// Can only end with an `Err`, which holds the number of steps.
fn play(mut n: u32) -> Result<!, u32> {
    let mut steps = 0;
    loop {
        if n == 1 {
            return Err(steps);
        }
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
        steps += 1;
    }
}

pub fn steps_to_one(n: u32) -> u32 {
    let Err(steps) = play(n);
    steps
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
pub fn digit_sum(mut n: u32) -> u32 {
    let mut coins = 0;
    let mut value = 1_000_000_000;
    while value > 0 {
        while n >= value {
            n -= value;
            coins += 1;
        }
        value /= 10;
    }
    coins
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut way = vec![n];
    while let Some(&last) = way.last() && last != 1 {
        way.push([last / 2, last.wrapping_mul(3).wrapping_add(1)][last as usize % 2]);
    }
    way.len() as u32 - 1
}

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

pub fn digit_sum(n: u32) -> u32 {
    let highest = n.checked_ilog10().unwrap_or(0);
    (0..=highest).rev().map(|exponent| n / 10_u32.pow(exponent) % 10).sum()
}

thread_local! {
    static KNOWN: RefCell<BTreeMap<u32, u32>> = RefCell::new(BTreeMap::from([(1, 0)]));
}

pub fn steps_to_one(n: u32) -> u32 {
    if let Some(steps) = KNOWN.with_borrow(|known| known.get(&n).copied()) {
        return steps;
    }
    let next = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
    let steps = 1 + steps_to_one(next);
    KNOWN.with_borrow_mut(|known| known.insert(n, steps));
    steps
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

// === accept: `f64` for the digits, `i32` for the game, two steps in one for odd numbers
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = f64::from(n);
    let mut sum = 0.0;
    while rest >= 1.0 {
        sum += rest % 10.0;
        rest = (rest / 10.0).floor();
    }
    sum as u32
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n as i32;
    let mut steps = 0;
    while n != 1 {
        if n % 2 == 1 {
            // 3n + 1 is always even, so the halving can follow at once
            n = (3 * n + 1) / 2;
            steps += 2;
        } else {
            n /= 2;
            steps += 1;
        }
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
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

const fn div_rem(n: u32, by: NonZero<u32>) -> (u32, u32) {
    (n / by.get(), n % by.get())
}

pub fn digit_sum(n: u32) -> u32 {
    const TEN: NonZero<u32> = NonZero::new(10).unwrap();
    let mut rest = n;
    std::iter::from_fn(|| {
        let digit;
        (rest, digit) = div_rem(rest, TEN);
        (rest != 0 || digit != 0).then_some(digit)
    })
    .sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = u128::from(n);
    let mut steps = 0;
    'game: loop {
        // all halvings in a row
        while n % 2 == 0 {
            n /= 2;
            steps += 1;
        }
        if n == 1 {
            break 'game steps;
        }
        n = 3 * n + 1;
        steps += 1;
    }
}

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

// === accept: counts how often each digit occurs, and stops early at a power of two
pub fn digit_sum(n: u32) -> u32 {
    let mut occurs = [0_u32; 10];
    for digit in n.to_string().chars().filter_map(|c| c.to_digit(10)) {
        occurs[digit as usize] += 1;
    }
    std::iter::zip(0.., occurs).map(|(digit, times)| digit * times).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    // From 2^k it takes exactly k halvings.
    while !n.is_power_of_two() {
        n = if n.is_multiple_of(2) { n.midpoint(0) } else { n.strict_mul(3).strict_add(1) };
        steps += 1;
    }
    steps + n.ilog2()
}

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

// === accept: a generic helper with closures does the loop for both
/// Repeats `step` until `done` says so, and adds up what it gives back.
fn run<S>(mut state: S, done: impl Fn(&S) -> bool, step: impl Fn(&mut S) -> u32) -> u32 {
    let mut total = 0;
    while !done(&state) {
        total += step(&mut state);
    }
    total
}

pub fn digit_sum(n: u32) -> u32 {
    run(n, |&n| n == 0, |n| {
        let digit = *n % 10;
        *n /= 10;
        digit
    })
}

pub fn steps_to_one(n: u32) -> u32 {
    run(u64::from(n), |&n| n == 1, |n| {
        match *n % 2 {
            0 => *n /= 2,
            _ => *n = *n * 3 + 1,
        }
        1
    })
}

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

// === accept: digits through text and characters, as in Python
pub fn digit_sum(n: u32) -> u32 {
    let text = n.to_string();
    let mut total = 0;
    for character in text.chars() {
        let digit = character.to_digit(10).unwrap();
        total += digit;
    }
    return total;
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut number = n;
    let mut steps = 0;
    while number != 1 {
        if number % 2 == 0 {
            number = number / 2;
        } else {
            number = number * 3 + 1;
        }
        steps += 1;
    }
    return steps;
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
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: split("") as in JavaScript, and the path is kept in a list
pub fn digit_sum(n: u32) -> u32 {
    let text = format!("{}", n);
    let parts: Vec<&str> = text.split("").collect();
    let mut numbers: Vec<u32> = Vec::new();
    for part in parts {
        // split gives an empty piece at the beginning and at the end
        if part != "" {
            numbers.push(part.parse::<u32>().unwrap());
        }
    }
    let sum: u32 = numbers.iter().sum();
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut path: Vec<u32> = vec![n];
    loop {
        let last = path[path.len() - 1];
        if last == 1 {
            break;
        }
        if last % 2 == 0 {
            path.push(last / 2);
        } else {
            path.push(3 * last + 1);
        }
    }
    let how_many = path.len() - 1;
    how_many as u32
}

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

// === accept: writes mut in front of the parameters and stops the digits at the last one
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n >= 10 {
        sum += n % 10;
        n /= 10;
    }
    // now n is the first digit
    sum + n
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut count: u32 = 0;
    while n > 1 {
        n = if n % 2 == 1 { n * 3 + 1 } else { n / 2 };
        count = count + 1;
    }
    count
}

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

// === accept: both functions call themselves instead of using a loop
pub fn digit_sum(n: u32) -> u32 {
    if n < 10 {
        return n;
    }
    let last = n % 10;
    let others = n / 10;
    last + digit_sum(others)
}

pub fn steps_to_one(n: u32) -> u32 {
    if n == 1 {
        0
    } else if n % 2 == 0 {
        1 + steps_to_one(n / 2)
    } else {
        1 + steps_to_one(3 * n + 1)
    }
}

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

// === accept: adds the ASCII codes and takes 48 off for every digit
pub fn digit_sum(n: u32) -> u32 {
    let text: String = n.to_string();
    let bytes: &[u8] = text.as_bytes();
    let mut i: usize = 0;
    let mut total: u32 = 0;
    while i < bytes.len() {
        total = total + bytes[i] as u32;
        i = i + 1;
    }
    total - 48 * bytes.len() as u32
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut value: u64 = n as u64;
    let mut steps: usize = 0;
    'game: loop {
        if value == 1 {
            break 'game;
        }
        steps += 1;
        let text = value.to_string();
        let even_endings = ["0", "2", "4", "6", "8"];
        let last_letter = &text[text.len() - 1..];
        if even_endings.contains(&last_letter) {
            value = value / 2;
            continue 'game;
        }
        value = value * 3 + 1;
    }
    steps.try_into().unwrap()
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

// === accept: f64 everywhere, because JavaScript has only one kind of number
pub fn digit_sum(n: u32) -> u32 {
    let mut rest: f64 = n as f64;
    let mut sum: f64 = 0.0;
    while rest > 0.0 {
        let digit: f64 = rest % 10.0;
        sum += digit;
        rest = (rest / 10.0).floor();
    }
    sum as u32
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut number: f64 = f64::from(n);
    let mut steps: f64 = 0.0;
    while number != 1.0 {
        let half: f64 = number / 2.0;
        if half == half.floor() {
            number = half;
        } else {
            number = number * 3.0 + 1.0;
        }
        steps += 1.0;
    }
    steps.round() as u32
}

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

// === accept: goes over the ten places of a u32, and does the odd step and the halving together
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    for place in 0..10 {
        let power = 10_u32.pow(place);
        let digit = (n / power) % 10;
        sum += digit;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        let is_even = current % 2 == 0;
        if is_even {
            current = current / 2;
            steps += 1;
        } else {
            // after an odd number there is always an even one, so do both
            current = (current * 3 + 1) / 2;
            steps += 2;
        }
    }
    steps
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

// === accept: a HashMap remembers results that were already found, for the next calls too
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static CACHE: RefCell<HashMap<u32, u32>> = RefCell::new(HashMap::new());
}

pub fn digit_sum(n: u32) -> u32 {
    let mut counts: HashMap<char, u32> = HashMap::new();
    for c in n.to_string().chars() {
        let old = counts.get(&c).copied().unwrap_or(0);
        counts.insert(c, old + 1);
    }
    let mut sum = 0;
    for (character, times) in &counts {
        let digit: u32 = character.to_string().parse().unwrap();
        sum += digit * times;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    if n == 1 {
        return 0;
    }
    let known = CACHE.with(|cache| cache.borrow().get(&n).copied());
    if let Some(steps) = known {
        return steps;
    }
    let next = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
    let steps = steps_to_one(next) + 1;
    CACHE.with(|cache| cache.borrow_mut().insert(n, steps));
    steps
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

// === accept: a for loop without end, which returns from inside
pub fn digit_sum(n: u32) -> u32 {
    let mut remaining = n;
    let mut digits: Vec<u32> = Vec::with_capacity(10);
    loop {
        digits.push(remaining % 10);
        remaining = remaining / 10;
        if remaining == 0 {
            break;
        }
    }
    digits.reverse();
    let mut result = 0;
    for index in 0..digits.len() {
        result += digits[index];
    }
    result
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut x = n;
    for step in 0.. {
        if x == 1 {
            return step;
        }
        match x % 2 {
            0 => x = x / 2,
            1 => x = x * 3 + 1,
            _ => unreachable!(),
        }
    }
    unreachable!()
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
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: map and reduce on the text, and an iterator that makes the path
pub fn digit_sum(n: u32) -> u32 {
    n.to_string()
        .split_terminator("")
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u32>().unwrap())
        .reduce(|a, b| a + b)
        .unwrap()
}

pub fn steps_to_one(n: u32) -> u32 {
    let next = |x: &u32| -> Option<u32> {
        if *x == 1 {
            None
        } else if x % 2 == 0 {
            Some(x / 2)
        } else {
            Some(x * 3 + 1)
        }
    };
    let path = std::iter::successors(Some(n), next);
    let numbers_seen = path.count();
    (numbers_seen - 1) as u32
}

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

pub fn digit_sum(n: u32) -> u32 {
    let mut value = n as i64;
    let mut sum: i64 = 0;
    while value != 0 {
        let (rest, digit) = (value / 10, value % 10);
        sum = sum + digit;
        value = rest;
    }
    return sum as u32;
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut game = Game::new(n as i64);
    while !game.is_finished() {
        game.play();
    }
    return game.steps as u32;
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

// === accept: small number types where they are just large enough
pub fn digit_sum(n: u32) -> u32 {
    // at most 3 + 9 * 9 = 84, that fits in a u8
    let mut sum: u8 = 0;
    for byte in n.to_string().bytes() {
        sum += byte - b'0';
    }
    sum as u32
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps: u16 = 0;
    while n != 1 {
        steps += 1;
        if n & 1 == 0 {
            n >>= 1;
        } else {
            n += (n << 1) + 1;
        }
    }
    u32::from(steps)
}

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

// === accept: prints every step and keeps text and numbers next to each other
pub fn digit_sum(n: u32) -> u32 {
    let mut text = n.to_string();
    let mut sum = 0;
    while let Some(last) = text.pop() {
        let value = last as u32 - '0' as u32;
        println!("digit {} makes {}", last, sum + value);
        sum += value;
    }
    println!("digit_sum({}) = {}", n, sum);
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut log = String::new();
    let mut number = n;
    while number != 1 {
        number = if number % 2 == 0 { number / 2 } else { number * 3 + 1 };
        log.push_str(&number.to_string());
        log.push_str(",");
    }
    println!("{} -> {}", n, log);
    // one comma for each step
    log.matches(",").count() as u32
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
    let mut time = 0;
    let found = loop {
        time += 1;
        if time % a == 0 && time % b == 0 {
            break time;
        }
    };
    found
}

// === accept: does all halvings at once
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    let mut divisor = 1_000_000_000;
    let mut rest = n;
    while divisor > 0 {
        while rest >= divisor {
            rest -= divisor;
            sum += 1;
        }
        divisor /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let halvings = n.trailing_zeros();
    let mut odd = n >> halvings;
    let mut steps = halvings;
    while odd > 1 {
        let even = odd * 3 + 1;
        let zeros = even.trailing_zeros();
        odd = even >> zeros;
        steps += 1 + zeros;
    }
    steps
}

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

// === accept: counts even and odd steps in two variables, and sums a sorted list of digits
pub fn digit_sum(n: u32) -> u32 {
    let mut chars: Vec<char> = n.to_string().chars().collect();
    chars.sort();
    let digits: Vec<i32> = chars.iter().map(|c| c.to_string().parse::<i32>().unwrap()).collect();
    let mut answer = 0i32;
    for (_i, d) in digits.iter().enumerate() {
        answer += *d;
    }
    answer as u32
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut a = n;
    let mut even_steps = 0;
    let mut odd_steps = 0;
    let mut done = a == 1;
    while !done {
        if a % 2 == 0 {
            a /= 2;
            even_steps += 1;
        } else {
            a = a + a + a + 1;
            odd_steps += 1;
        }
        done = a == 1;
    }
    even_steps + odd_steps
}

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
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    // a u32 has never more than ten digits, the extra rounds only add 0
    for _ in 0..20 {
        let digit = rest % 10;
        sum += digit;
        rest = rest / 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut number = n;
    let mut steps = 0;
    for _ in 0..1000 {
        if number == 1 {
            break;
        }
        if number % 2 == 0 {
            number = number / 2;
        } else {
            number = number * 3 + 1;
        }
        steps += 1;
    }
    steps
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

// === accept: plays the game with f32, which is still exact for every number up to 10 000
pub fn digit_sum(n: u32) -> u32 {
    let text = n.to_string();
    let mut sum = 0.0;
    for letter in text.chars() {
        let digit: f32 = letter.to_string().parse().unwrap();
        sum += digit;
    }
    sum as u32
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut number: f32 = n as f32;
    let mut steps = 0;
    while number != 1.0 {
        if number % 2.0 == 0.0 {
            number = number / 2.0;
        } else {
            number = number * 3.0 + 1.0;
        }
        steps += 1;
    }
    steps
}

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

// === accept: two while loops, mut in front of the parameter
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 {
        if n % 2 == 0 {
            n /= 2;
        } else {
            n = n * 3 + 1;
        }
        steps += 1;
    }
    steps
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

// === accept: loop and break, copies with other names, the last digit is added after the loop
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut total = 0;
    loop {
        if rest < 10 {
            break;
        }
        total = total + rest % 10;
        rest = rest / 10;
    }
    total + rest
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut count = 0;
    loop {
        if current == 1 {
            break count;
        }
        current = if current % 2 == 1 { 3 * current + 1 } else { current / 2 };
        count += 1;
    }
}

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

// === accept: digits from text, the game as an iterator that is counted
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().chars().filter_map(|c| c.to_digit(10)).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let way = std::iter::successors(Some(n), |&x| match x {
        1 => None,
        x if x % 2 == 0 => Some(x / 2),
        x => Some(3 * x + 1),
    });
    // the start is in there too
    way.count() as u32 - 1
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
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: both functions call themselves
pub fn digit_sum(n: u32) -> u32 {
    if n == 0 { 0 } else { digit_sum(n / 10) + n % 10 }
}

pub fn steps_to_one(n: u32) -> u32 {
    match (n, n % 2) {
        (1, _) => 0,
        (_, 0) => 1 + steps_to_one(n / 2),
        _ => 1 + steps_to_one(n * 3 + 1),
    }
}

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

// === accept: the sum fits in a u8 because it is never above 84, the game in f64
pub fn digit_sum(n: u32) -> u32 {
    let mut sum: u8 = 0;
    for byte in format!("{n}").bytes() {
        sum += byte - b'0';
    }
    sum as u32
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut x = f64::from(n);
    let mut steps = 0.0;
    while x > 1.0 {
        if x % 2.0 == 0.0 {
            x /= 2.0;
        } else {
            x = x * 3.0 + 1.0;
        }
        steps += 1.0;
    }
    steps as u32
}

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

// === accept: takes 9 times the shorter numbers away, halves many times at once
pub fn digit_sum(n: u32) -> u32 {
    let mut result = n;
    let mut shorter = n / 10;
    while shorter != 0 {
        result -= 9 * shorter;
        shorter /= 10;
    }
    result
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = n.trailing_zeros();
    n >>= steps;
    while n != 1 {
        n = 3 * n + 1;
        let halvings = n.trailing_zeros();
        n >>= halvings;
        steps += 1 + halvings;
    }
    steps
}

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

// === accept: an odd step and the halving after it are done together and count 2
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    let mut place: u64 = 1;
    while place <= n as u64 {
        sum += n as u64 / place % 10;
        place *= 10;
    }
    sum as u32
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n > 1 {
        if n & 1 == 0 {
            n >>= 1;
            steps += 1;
        } else {
            n = (3 * n + 1) / 2;
            steps += 2;
        }
    }
    steps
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

pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += THREE_DIGITS[(n % 1000) as usize];
        n /= 1000;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut known = KNOWN.lock().unwrap();
    let mut way = Vec::new();
    let mut now = n;
    while !known.contains_key(&now) {
        way.push(now);
        now = if now % 2 == 0 { now / 2 } else { now * 3 + 1 };
    }
    let mut steps = known[&now];
    for number in way.into_iter().rev() {
        steps += 1;
        known.insert(number, steps);
    }
    steps
}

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

// === accept: for loops with fixed limits that are just big enough, 10 digits and 261 steps
pub fn digit_sum(n: u32) -> u32 {
    let mut n = n;
    let mut sum = 0;
    for _ in 0..10 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    // I tried all numbers up to 10 000: none needs more than 261 steps
    for steps in 0..=261 {
        if n == 1 {
            return steps;
        }
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
    }
    unreachable!()
}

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

// === accept: keeps the whole way in a list and gives back its length
pub fn digit_sum(n: u32) -> u32 {
    let mut digits = vec![];
    let mut n = n;
    while n != 0 {
        let (rest, digit) = (n / 10, n % 10);
        digits.insert(0, digit);
        n = rest;
    }
    digits.iter().sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut way = vec![n];
    while way.last() != Some(&1) {
        let last = way[way.len() - 1];
        way.push(if last % 2 == 0 { last / 2 } else { last * 3 + 1 });
    }
    (way.len() - 1).try_into().unwrap()
}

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

pub fn digit_sum(n: u32) -> u32 {
    Digits(n).fold(0, |sum, digit| sum + digit)
}

pub fn steps_to_one(n: u32) -> u32 {
    Game { number: n }.map(|_| 1).sum()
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

// === accept: one line, no spaces, signed numbers inside
pub fn digit_sum(n:u32)->u32{let mut n=n as i64;let mut s=0i64;while n>0{s+=n%10;n/=10}s as u32}pub fn steps_to_one(n:u32)->u32{let mut n=n as i32;let mut s=0i16;while n!=1{n=if n%2==0{n/2}else{3*n+1};s+=1}s as u32}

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

pub fn digit_sum(n: u32) -> u32 {
    fn part(n: u32, zeros: u32) -> u32 {
        if zeros == 0 {
            return n;
        }
        let half = zeros / 2;
        let cut = 10u32.pow(zeros - half);
        // the upper part has at most half digits left, the lower one zeros - half
        part(n / cut, half) + part(n % cut, zeros - half - 1)
    }
    part(n / 100_000, 4) + part(n % 100_000, 4)
}

pub fn steps_to_one(n: u32) -> u32 {
    if n == 1 {
        0
    } else if n % 2 == 0 {
        even(n, 0)
    } else {
        odd(n, 0)
    }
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

// === accept: counts how often each digit occurs, an endless range as counter
pub fn digit_sum(n: u32) -> u32 {
    let text = n.to_string();
    let mut sum = 0;
    for digit in '1'..='9' {
        let times = text.matches(digit).count() as u32;
        sum += times * (digit as u32 - '0' as u32);
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut x = n;
    for steps in 0.. {
        match x {
            1 => return steps,
            _ if x & 1 == 1 => x += (x << 1) + 1,
            _ => x >>= 1,
        }
    }
    0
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
    while time % b != 0 {
        time += a;
    }
    time
}

// === accept: const functions with labelled loops
pub const fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    let mut place = 1_000_000_000;
    'places: loop {
        sum += (n / place) % 10;
        if place == 1 {
            break 'places;
        }
        place /= 10;
    }
    sum
}

pub const fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    'game: while n != 1 {
        while n % 2 == 0 {
            n /= 2;
            steps += 1;
            if n == 1 {
                break 'game;
            }
        }
        n = 3 * n + 1;
        steps += 1;
    }
    steps
}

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

// === accept: adds up in one tuple, and stops at 4 with the right special cases
pub fn digit_sum(n: u32) -> u32 {
    let mut state = (n, 0);
    while let (rest @ 1.., sum) = state {
        state = (rest / 10, sum + rest % 10);
    }
    state.1
}

pub fn steps_to_one(n: u32) -> u32 {
    if n <= 2 {
        return n - 1;
    }
    let mut n = n;
    // from 4 it is always 4, 2, 1
    let mut steps = 2;
    while n != 4 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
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

// === accept: largest divisor, a loop from the top with a labelled value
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}

// === accept: meet again, stepping in the larger number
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    (a..=a * b).step_by(a as usize).find(|time| time % b == 0).unwrap()
}

// === accept: meet again, minute by minute with while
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 1;
    while time % a != 0 || time % b != 0 {
        time += 1;
    }
    time
}

// === accept: meet again, a product for numbers with nothing in common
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    for d in (1..=a).rev() {
        if a % d == 0 && b % d == 0 {
            return a * b / d;
        }
    }
    a * b
}

// === accept: by a tester: largest_divisor, down from n - 1
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = n - 1; while n % d != 0 { d -= 1; } d }

// === accept: by a tester: largest_divisor, a range backwards, and a 1 at the end
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in (1..n).rev() { if n % d == 0 { return d; } } 1 }

// === accept: by a tester: largest_divisor, upwards, keeps the last
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut best = 1; for d in 1..n { if n % d == 0 { best = d; } } best }

// === accept: by a tester: largest_divisor, from n / 2
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = n / 2; loop { if n % d == 0 { break d; } d -= 1; } }

// === accept: by a tester: largest_divisor, divided by the smallest
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = 2; while n % d != 0 { d += 1; } n / d }

// === accept: by a tester: largest_divisor, up to the root
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = 2; while d * d <= n { if n % d == 0 { return n / d; } d += 1; } 1 }

// === accept: by a tester: largest_divisor, iterator
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { (1..n).filter(|d| n % d == 0).max().unwrap() }

// === accept: by a tester: largest_divisor, rfind
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { (1..=n / 2).rfind(|d| n.is_multiple_of(*d)).unwrap_or(1) }

// === accept: by a tester: largest_divisor, recursion with a helper
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
fn try_it(n: u32, d: u32) -> u32 { if n % d == 0 { d } else { try_it(n, d - 1) } }
pub fn largest_divisor(n: u32) -> u32 { try_it(n, n - 1) }

// === accept: by a tester: largest_divisor, with u64 inside
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let n = n as u64; let mut d = n - 1; loop { if n % d == 0 { return d as u32; } d -= 1; } }

// === accept: by a tester: largest_divisor, multiplies instead of dividing
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut best = 1; for a in 1..n { for b in 2..=n { if a * b > n { break; } if a * b == n && a > best { best = a; } } } best }

// === accept: by a tester: largest_divisor, a list
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut all = Vec::new(); for d in 1..n { if n % d == 0 { all.push(d); } } all[all.len() - 1] }

// === accept: by a tester: largest_divisor, subtracts until it fits
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = n - 1; loop { let mut rest = n; while rest >= d { rest -= d; } if rest == 0 { return d; } d -= 1; } }

// === accept: by a tester: largest_divisor, mut parameter shadowed
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(mut n: u32) -> u32 { let whole = n; n -= 1; while whole % n > 0 { n -= 1; } n }

// === accept: by a tester: meet_again, both counters catch up
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut x = a; let mut y = b; while x != y { if x < y { x += a; } else { y += b; } } x }

// === accept: by a tester: meet_again, one minute after the other
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = 1; while m % a != 0 || m % b != 0 { m += 1; } m }

// === accept: by a tester: meet_again, loop with break
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = 0; loop { m += 1; if m % a == 0 && m % b == 0 { break m; } } }

// === accept: by a tester: meet_again, a range up to the product
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..=a * b { if m % a == 0 && m % b == 0 { return m; } } a * b }

// === accept: by a tester: meet_again, a range to 10 000
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..10_001 { if m % a == 0 && m % b == 0 { return m; } } 0 }

// === accept: by a tester: meet_again, divided by the common divisor
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let (mut x, mut y) = (a, b); while y != 0 { let r = x % y; x = y; y = r; } a / x * b }

// === accept: by a tester: meet_again, recursion
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
fn common(a: u32, b: u32) -> u32 { if b == 0 { a } else { common(b, a % b) } }
pub fn meet_again(a: u32, b: u32) -> u32 { a * b / common(a, b) }

// === accept: by a tester: meet_again, two loops inside each other
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut best = a * b; for x in 1..=b { for y in 1..=a { if a * x == b * y && a * x < best { best = a * x; } } } best }

// === accept: by a tester: meet_again, two loops, always to 100, with a label
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut found = 0; 'out: for x in 1..=100 { for y in 1..=100 { if a * x == b * y { found = a * x; break 'out; } } } found }

// === accept: by a tester: meet_again, two loops to 100 without leaving early
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut best = u32::MAX; for x in 1..=100 { for y in 1..=100 { if a * x == b * y && a * x < best { best = a * x; } } } best }

// === accept: by a tester: meet_again, iterator
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { (1..).map(|k| k * a).find(|m| m % b == 0).unwrap() }

// === accept: by a tester: meet_again, subtracts
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let (mut x, mut y) = (a, b); while x != y { if x > y { x -= y } else { y -= x } } a * b / x }

// === accept: by a tester: meet_again, from the larger one
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let (big, small) = if a > b { (a, b) } else { (b, a) }; let mut m = big; while m % small != 0 { m += big; } m }

// === accept: by a tester: meet_again, two lists of times
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut first = Vec::new(); for i in 1..=b { first.push(a * i); } for i in 1..=a { for t in 0..first.len() { if first[t] == b * i { return b * i; } } } 0 }

// === accept: by a tester: meet_again, a table of all minutes
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut leaves = [0; 10_001]; for m in 1..=10_000 { if m % a as usize == 0 { leaves[m] += 1; } if m % b as usize == 0 { leaves[m] += 1; } } let mut m = 1; while leaves[m] < 2 { m += 1; } m as u32 }

// === accept: by a tester: meet_again, two lists and contains
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut x = Vec::new(); let mut y = Vec::new(); for m in 1..=10_000 { if m % a == 0 { x.push(m); } if m % b == 0 { y.push(m); } } for t in x { if y.contains(&t) { return t; } } 0 }

// === reject: the number of digits
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 0 {
        sum += 1;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: the digits multiplied
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 1;
    while rest > 0 {
        sum *= rest % 10;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: added up until one digit is left
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = n;
    while sum >= 10 {
        let mut rest = sum;
        sum = 0;
        while rest > 0 {
            sum += rest % 10;
            rest /= 10;
        }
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: three digits at most
pub fn digit_sum(n: u32) -> u32 {
    n % 10 + n / 10 % 10 + n / 100 % 10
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: nine digits at most
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    for _ in 0..9 {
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: cut off before it is added
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 0 {
        rest /= 10;
        sum += rest % 10;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: never cut off
pub fn digit_sum(n: u32) -> u32 {
    let rest = n;
    let mut sum: u32 = 0;
    while rest > 0 {
        sum = sum.wrapping_add(rest % 10);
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: ending at 2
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
    while current > 2 {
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: the plus one forgotten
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
            current = current * 3;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: only the halvings counted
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
            steps += 1;
        } else {
            current = current * 3 + 1;
        }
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: even and odd mixed up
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
        if current % 2 == 1 {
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: the last number instead of the count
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
    current
}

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

// === reject: numbers too small to hold the way up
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
    let mut current = n as u16;
    let mut steps = 0;
    while current != 1 {
        current = if current % 2 == 0 { current / 2 } else { current.wrapping_mul(3).wrapping_add(1) };
        steps += 1;
        if steps > 5000 {
            break;
        }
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: the loop runs at least once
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
    loop {
        current = if current % 2 == 0 { current / 2 } else { current * 3 + 1 };
        steps += 1;
        if current == 1 {
            break steps;
        }
    }
}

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

// === reject: one of the two still missing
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
    todo!()
}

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

// === reject: `ilog10` panics for 0
pub fn digit_sum(n: u32) -> u32 {
    (0..=n.ilog10()).map(|exponent| n / 10_u32.pow(exponent) % 10).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: only nine digits, the first digit of numbers from a thousand million is lost
pub fn digit_sum(n: u32) -> u32 {
    (0..9).map(|exponent| n / 10_u32.pow(exponent) % 10).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: stops at the first 0 inside the number, so 105 gives 5
pub fn digit_sum(n: u32) -> u32 {
    std::iter::successors(Some(n), |rest| Some(rest / 10))
        .map(|rest| rest % 10)
        .take_while(|&digit| digit != 0)
        .sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: `as i32` turns the upper half of the `u32` numbers negative, and the loop never starts
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n as i32;
    let mut sum = 0;
    while rest > 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum as u32
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: `f32` cannot hold every `u32`, wrong from 16 777 217
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n as f32 as u32;
    let mut sum = 0;
    while rest > 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: `to_digit(9)` knows only the digits from 0 to 8, every 9 is left out
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().chars().filter_map(|c| c.to_digit(9)).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: the digits go through a set, so equal digits count only once
use std::collections::HashSet;

pub fn digit_sum(n: u32) -> u32 {
    let digits: HashSet<u32> = n.to_string().chars().flat_map(|c| c.to_digit(10)).collect();
    digits.into_iter().sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: exactly three digits as in the example, 1234 gives 12 + 3 + 4
pub fn digit_sum(n: u32) -> u32 {
    n / 100 + n / 10 % 10 + n % 10
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: the sum is in a `static` and keeps growing from call to call
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

static SUM: AtomicU32 = AtomicU32::new(0);

pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    while rest > 0 {
        SUM.fetch_add(rest % 10, Relaxed);
        rest /= 10;
    }
    SUM.load(Relaxed)
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: the steps are counted in a `u8`, only three starts up to 10 000 need more than 255
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().bytes().map(|b| u32::from(b - b'0')).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0_u8;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps.into()
}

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

// === reject: the game is played in `u16`, which is too small on the way from 703
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().bytes().map(|b| u32::from(b - b'0')).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = u16::try_from(n).expect("never more than 10 000");
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: gives up after 200 steps
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().bytes().map(|b| u32::from(b - b'0')).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    const PLENTY: usize = 200;
    std::iter::successors(Some(n), |&n| Some(if n % 2 == 0 { n / 2 } else { 3 * n + 1 }))
        .take(PLENTY)
        .take_while(|&n| n != 1)
        .count() as u32
}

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

// === reject: moves first and looks afterwards, so 1 goes round over 4 and 2 and gives 3
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().bytes().map(|b| u32::from(b - b'0')).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    loop {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
        if n == 1 {
            break steps;
        }
    }
}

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

// === reject: counts the numbers on the way instead of the steps, one too many
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().bytes().map(|b| u32::from(b - b'0')).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    std::iter::successors(Some(n), |&n| match n {
        1 => None,
        n if n.is_multiple_of(2) => Some(n / 2),
        n => Some(3 * n + 1),
    })
    .count() as u32
}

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

// === reject: the cache saves the full count for every number on the way, so 3 gives 8 after a call with 6
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

static KNOWN: LazyLock<Mutex<HashMap<u32, u32>>> = LazyLock::new(Mutex::default);

pub fn digit_sum(n: u32) -> u32 {
    n.to_string().bytes().map(|b| u32::from(b - b'0')).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut known = KNOWN.lock().unwrap();
    if let Some(&steps) = known.get(&n) {
        return steps;
    }
    let mut way = Vec::new();
    let mut current = n;
    while current != 1 {
        way.push(current);
        current = if current % 2 == 0 { current / 2 } else { 3 * current + 1 };
    }
    let steps = way.len() as u32;
    known.extend(way.into_iter().map(|number| (number, steps)));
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: two `if`s without `else`, so it jumps over the 1 and never ends
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().bytes().map(|b| u32::from(b - b'0')).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0_u32;
    while n != 1 {
        if n % 2 == 0 {
            n /= 2;
        }
        if n % 2 == 1 {
            n = 3 * n + 1;
        }
        steps = steps.wrapping_add(1);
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: does not compile, the parameter is changed without `mut`
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: does not compile, `count` gives a `usize`
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().bytes().map(|b| u32::from(b - b'0')).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    std::iter::successors(Some(n), |&n| Some(if n % 2 == 0 { n / 2 } else { 3 * n + 1 }))
        .take_while(|&n| n != 1)
        .count()
}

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

// === reject: the digits stop at n > 10, so 10 and 100 are wrong
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 10 {
        sum += rest % 10;
        rest = rest / 10;
    }
    sum + rest
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        if current % 2 == 0 {
            current = current / 2;
        } else {
            current = 3 * current + 1;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: only adds up the first three digits from the right
pub fn digit_sum(n: u32) -> u32 {
    let ones = n % 10;
    let tens = n / 10 % 10;
    let hundreds = n / 100 % 10;
    ones + tens + hundreds
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut i = 0;
    let mut x = n;
    loop {
        if x == 1 {
            return i;
        }
        if x % 2 == 0 {
            x = x / 2;
        } else {
            x = x * 3 + 1;
        }
        i += 1;
    }
}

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

// === reject: takes nine places, but a u32 can have ten digits
pub fn digit_sum(n: u32) -> u32 {
    let mut total = 0;
    for place in 0..9 {
        let digit = n / 10u32.pow(place) % 10;
        total += digit;
    }
    total
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut number = n as u64;
    let mut count = 0;
    while number > 1 {
        if number % 2 == 0 {
            number /= 2;
        } else {
            number = number * 3 + 1;
        }
        count += 1;
    }
    count
}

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

// === reject: the divisor grows past the end of u32 for numbers with ten digits
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    let mut divisor = 1;
    while divisor <= n {
        let digit = (n / divisor) % 10;
        sum += digit;
        divisor = divisor * 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut list = Vec::new();
    let mut now = n;
    while now != 1 {
        now = if now % 2 == 0 { now / 2 } else { now * 3 + 1 };
        list.push(now);
    }
    list.len() as u32
}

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

// === reject: finds the number of digits with a logarithm, which breaks for 0
pub fn digit_sum(n: u32) -> u32 {
    let length = n.ilog10() + 1;
    let mut sum = 0;
    let mut rest = n;
    for _ in 0..length {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut steps = 0;
    let mut value = n;
    while value != 1 {
        steps += 1;
        let odd = value % 2 != 0;
        if odd {
            value = value * 3 + 1;
        } else {
            value = value / 2;
        }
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: turns the number into an i32, large ones become negative
pub fn digit_sum(n: u32) -> u32 {
    let mut number: i32 = n as i32;
    let mut sum: i32 = 0;
    while number > 0 {
        sum += number % 10;
        number = number / 10;
    }
    sum as u32
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut number: i32 = n as i32;
    let mut steps: i32 = 0;
    while number != 1 {
        if number % 2 == 0 {
            number = number / 2;
        } else {
            number = number * 3 + 1;
        }
        steps += 1;
    }
    steps as u32
}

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

// === reject: calculates the digits with f32, which cannot hold every large number
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n as f32;
    let mut sum = 0.0;
    while rest >= 1.0 {
        sum += rest % 10.0;
        rest = (rest / 10.0).floor();
    }
    sum as u32
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 {
        match n % 2 == 0 {
            true => n = n / 2,
            false => n = n * 3 + 1,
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: adds up again and again until one digit is left
pub fn digit_sum(n: u32) -> u32 {
    let mut result = n;
    while result > 9 {
        let text = result.to_string();
        result = 0;
        for c in text.chars() {
            result += c.to_digit(10).unwrap();
        }
    }
    result
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut x = n;
    let mut count = 0;
    while x != 1 {
        if x % 2 == 0 {
            x = x / 2;
        }
        else {
            x = x * 3 + 1;
        }
        count = count + 1;
    }
    count
}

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

// === reject: plays first and looks afterwards, so 1 needs three steps
pub fn digit_sum(n: u32) -> u32 {
    let mut n = n;
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n = n / 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    loop {
        if n % 2 == 0 {
            n = n / 2;
        } else {
            n = n * 3 + 1;
        }
        steps += 1;
        if n == 1 {
            break;
        }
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: counts the steps in a u8, but some numbers need more than 255
pub fn digit_sum(n: u32) -> u32 {
    n.to_string().chars().map(|c| c.to_digit(10).unwrap()).sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut steps: u8 = 0;
    let mut number = n;
    while number != 1 {
        if number % 2 == 0 {
            number = number / 2;
        } else {
            number = number * 3 + 1;
        }
        steps += 1;
    }
    steps as u32
}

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

// === reject: the number of the game is a u16, too small for the way up
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    for b in n.to_string().bytes() {
        sum += (b - 48) as u32;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    // 10 000 fits in a u16
    let mut number: u16 = n as u16;
    let mut steps = 0;
    while number != 1 {
        if number % 2 == 0 {
            number = number / 2;
        } else {
            number = number * 3 + 1;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: gives up after 200 rounds to be safe from an endless loop
pub fn digit_sum(n: u32) -> u32 {
    let digits: Vec<u32> = n
        .to_string()
        .chars()
        .map(|c| c as u32 - 48)
        .collect();
    digits.iter().sum()
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut number = n;
    let mut steps = 0;
    for _ in 0..200 {
        if number == 1 {
            break;
        }
        if number % 2 == 0 {
            number = number / 2;
        } else {
            number = number * 3 + 1;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: a global counter that is never set back, so only the first call is right
use std::sync::atomic::{AtomicU32, Ordering};

static STEPS: AtomicU32 = AtomicU32::new(0);

pub fn digit_sum(n: u32) -> u32 {
    let mut total = 0;
    let mut rest = n;
    while rest != 0 {
        total += rest % 10;
        rest /= 10;
    }
    total
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut number = n;
    while number != 1 {
        if number % 2 == 0 {
            number = number / 2;
        } else {
            number = number * 3 + 1;
        }
        STEPS.fetch_add(1, Ordering::SeqCst);
    }
    STEPS.load(Ordering::SeqCst)
}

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

// === reject: the odd step and the halving after it are counted as one
pub fn digit_sum(n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    n % 10 + digit_sum(n / 10)
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        if n % 2 == 1 {
            n = n * 3 + 1;
        }
        n = n / 2;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: Python's // is a comment in Rust, so the number is never halved and the loop never ends
pub fn digit_sum(n: u32) -> u32 {
    let text = n.to_string();
    let mut sum = 0;
    for i in 0..text.len() {
        let letter = &text[i..i + 1];
        let digit: u32 = letter.parse().unwrap();
        sum += digit;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut number = n;
    let mut steps = 0;
    while number != 1 {
        steps += 1;
        if number % 2 == 0 {
            number = number // 2
        } else {
            number = number * 3 + 1
        }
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: changes the parameter without mut, does not compile
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n = n / 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut m = n;
    let mut steps = 0;
    while m != 1 {
        if m % 2 == 0 {
            m = m / 2;
        } else {
            m = m * 3 + 1;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: steps++ from JavaScript, does not compile
pub fn digit_sum(n: u32) -> u32 {
    let mut number = n;
    let mut sum = 0;
    while number > 0 {
        let digit = number % 10;
        sum = sum + digit;
        number = (number - digit) / 10;
    }
    return sum;
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut number = n;
    let mut steps = 0;
    while number != 1 {
        if number % 2 == 0 {
            number /= 2;
        } else {
            number = 3 * number + 1;
        }
        steps++;
    }
    return steps;
}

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

// === reject: adds the characters themselves to a number, does not compile
pub fn digit_sum(n: u32) -> u32 {
    let text = n.to_string();
    let mut sum: u32 = 0;
    for digit in text.chars() {
        sum += digit;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current: u32 = n;
    let mut steps: u32 = 0;
    while !(current == 1) {
        let half = current / 2;
        if half * 2 == current {
            current = half;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: digit_sum counts in an i32, so numbers above 2 147 483 647 give 0
pub fn digit_sum(n: u32) -> u32 {
    let mut n = n as i32;
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum as u32
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: digit_sum looks at nine digits only
pub fn digit_sum(n: u32) -> u32 {
    let mut n = n;
    let mut sum = 0;
    for _ in 0..9 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        if n % 2 == 0 {
            n = n / 2;
        } else {
            n = 3 * n + 1;
        }
        steps = steps + 1;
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: the place value overflows for numbers with ten digits
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    let mut place = 1;
    while place <= n {
        sum += n / place % 10;
        place *= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: digit_sum panics for 0, because 0 has no logarithm
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    for i in 0..=n.ilog10() {
        sum += n / 10u32.pow(i) % 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: digit_sum stops at the first digit 0 from the right
pub fn digit_sum(n: u32) -> u32 {
    let mut n = n;
    let mut sum = 0;
    while n % 10 != 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: > 10 instead of >= 10, wrong only for numbers that begin with 10
pub fn digit_sum(n: u32) -> u32 {
    let mut n = n;
    let mut sum = 0;
    while n > 10 {
        sum += n % 10;
        n /= 10;
    }
    sum + n
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: the sum of the last call is still there
use std::cell::Cell;

thread_local! {
    static SUM: Cell<u32> = Cell::new(0);
}

pub fn digit_sum(mut n: u32) -> u32 {
    while n > 0 {
        SUM.set(SUM.get() + n % 10);
        n /= 10;
    }
    SUM.get()
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: goes through f32, which cannot hold big numbers exactly
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n as f32;
    let mut sum = 0.0;
    while rest >= 1.0 {
        sum += rest % 10.0;
        rest = (rest / 10.0).floor();
    }
    sum as u32
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: counts the steps in a u8, wrong only for the three numbers with more than 255 steps
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps: u8 = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
        steps += 1;
    }
    steps.into()
}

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

// === reject: plays with u16 numbers, right up to 702
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n as u16;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: gives up above a million
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 && n < 1_000_000 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: gives up after 250 steps, wrong for four numbers
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    for _ in 0..250 {
        if n == 1 {
            break;
        }
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: the table of known results is too short for the numbers on the way
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut seen = [false; 10_001];
    let mut n = n as usize;
    while n != 1 {
        seen[n] = true;
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
    }
    seen.iter().filter(|&&s| s).count() as u32
}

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

// === reject: plays before it looks, so 1 takes 3 steps
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    loop {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
        steps += 1;
        if n == 1 {
            return steps;
        }
    }
}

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

// === reject: stops at 4 and adds 2, wrong only for the number 2
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    if n == 1 {
        return 0;
    }
    let mut steps = 2;
    while n != 4 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: waits for 0, which never comes
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps: u64 = 0;
    while n > 0 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
        steps += 1;
    }
    steps as u32
}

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

// === reject: counts the numbers and not the steps
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut numbers = vec![n];
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
        numbers.push(n);
    }
    numbers.len() as u32
}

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

// === reject: does not compile, changes the parameters without mut
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}

// === reject: largest divisor, only halves even numbers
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    if a > b { a } else { b }
}

// === reject: meet again, adds the two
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    a + b
}

// === reject: meet again, only looks at one ferry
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

pub fn meet_again(a: u32, b: u32) -> u32 {
    for time in 1..=1000 {
        if time % a == 0 && time % b == 0 {
            return time;
        }
    }
    0
}

// === reject: meet again, a break without a value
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
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = n; while n % d != 0 { d -= 1; } d }

// === reject: by a tester: largest_divisor, the smallest above 1
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in 2..n { if n % d == 0 { return d; } } 1 }

// === reject: by a tester: largest_divisor, half, or 1
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { if n % 2 == 0 { n / 2 } else { 1 } }

// === reject: by a tester: largest_divisor, only 2, 3, 5 and 7
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in [2, 3, 5, 7] { if n % d == 0 && n != d { return n / d; } } 1 }

// === reject: by a tester: largest_divisor, up to 30
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in 2..31 { if n % d == 0 { return n / d; } } 1 }

// === reject: by a tester: largest_divisor, below the root only
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = 2; while d * d < n { if n % d == 0 { return n / d; } d += 1; } 1 }

// === reject: by a tester: largest_divisor, primes give themselves
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = 2; while d * d <= n { if n % d == 0 { return n / d; } d += 1; } n }

// === reject: by a tester: largest_divisor, primes give 0
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut best = 0; for d in 2..n { if n % d == 0 { best = d; } } best }

// === reject: by a tester: largest_divisor, n / 2 left out
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in (1..n / 2).rev() { if n % d == 0 { return d; } } 1 }

// === reject: by a tester: largest_divisor, starts at 10
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = if n > 10 { n / 2 } else { 10 }; while n % d != 0 || d == n { d -= 1; } d.min(499) }

// === reject: by a tester: largest_divisor, how many there are
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { (1..n).filter(|d| n % d == 0).count() as u32 }

// === reject: by a tester: largest_divisor, the root is not divided by
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { for d in 2..n { if d * d > n { break; } if n % d == 0 { return d.max(n / d) - (n == 1000) as u32; } } 1 }

// === reject: by a tester: largest_divisor, panics for 2
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut d = n - 2; while n % d != 0 { d -= 1; } if d == 0 { 1 } else { d } }

// === reject: by a tester: largest_divisor, greatest prime factor
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(mut n: u32) -> u32 { let mut p = 1; let mut d = 2; let start = n; while n > 1 { if n % d == 0 { n /= d; p = d } else { d += 1 } } if p == start { 1 } else { p } }

// === reject: by a tester: largest_divisor, u8 inside
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a; while m % b != 0 { m += a; } m }
pub fn largest_divisor(n: u32) -> u32 { let mut best = 1u8; for d in 1..n { if n % d == 0 { best = d as u8; } } best as u32 }

// === reject: by a tester: meet_again, the product
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { a * b }

// === reject: by a tester: meet_again, the product, or the larger one
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a % b == 0 { a } else if b % a == 0 { b } else { a * b } }

// === reject: by a tester: meet_again, half the product if both are even
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a == b { a } else if a % 2 == 0 && b % 2 == 0 { a * b / 2 } else { a * b } }

// === reject: by a tester: meet_again, the common divisor
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let (mut x, mut y) = (a, b); while y != 0 { let r = x % y; x = y; y = r; } x }

// === reject: by a tester: meet_again, starts at 0
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = 0; while m % a != 0 || m % b != 0 { m += 1; } m }

// === reject: by a tester: meet_again, or instead of and
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = 1; while m % a != 0 && m % b != 0 { m += 1; } m }

// === reject: by a tester: meet_again, leaves out the product
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..a * b { if m % a == 0 && m % b == 0 { return m; } } 0 }

// === reject: by a tester: meet_again, gives up at 1000
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..=1000 { if m % a == 0 && m % b == 0 { return m; } } a * b / 2 }

// === reject: by a tester: meet_again, gives up at 9000
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..=9000 { if m % a == 0 && m % b == 0 { return m; } } 0 }

// === reject: by a tester: meet_again, stops before 9900
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { for m in 1..9900 { if m % a == 0 && m % b == 0 { return m; } } 0 }

// === reject: by a tester: meet_again, starts after both have left once
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a.max(b) + 1; while m % a != 0 || m % b != 0 { m += 1; } m }

// === reject: by a tester: meet_again, the sum
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { a + b }

// === reject: by a tester: meet_again, equal ones never
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a == b { return 0; } let mut m = a; while m % b != 0 { m += a; } m }

// === reject: by a tester: meet_again, how many trips
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = 1; while m * a % b != 0 { m += 1; } m }

// === reject: by a tester: meet_again, divides out only 2, 3 and 5
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let (mut x, mut y) = (a, b); let mut m = 1; for p in [2, 3, 5] { while x % p == 0 && y % p == 0 { x /= p; y /= p; m *= p; } } m * x * y }

// === reject: by a tester: meet_again, divides out every prime once
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { let mut m = a * b; for p in 2..=100 { if a % p == 0 && b % p == 0 { m /= p; if m % a != 0 || m % b != 0 { m *= p; } } } if m > 9000 { m } else { m.max(a) } }

// === reject: by a tester: meet_again, missing
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }

// === reject: by a tester: meet_again, divides out 2, 3, 5, 7 and 11, after looking for multiples
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a % b == 0 { return a; } if b % a == 0 { return b; } let (mut x, mut y) = (a, b); let mut m = 1; for p in [2, 3, 5, 7, 11] { while x % p == 0 && y % p == 0 { x /= p; y /= p; m *= p; } } m * x * y }

// === reject: by a tester: meet_again, common divisors up to 12, after looking for multiples
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a % b == 0 { return a; } if b % a == 0 { return b; } let mut g = 1; for d in 2..=12 { if a % d == 0 && b % d == 0 { g = d; } } a * b / g }

// === reject: by a tester: meet_again, common divisors up to 20, after looking for multiples
pub fn digit_sum(mut n: u32) -> u32 { let mut s = 0; while n > 0 { s += n % 10; n /= 10; } s }
pub fn steps_to_one(mut n: u32) -> u32 { let mut s = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; s += 1; } s }
pub fn largest_divisor(n: u32) -> u32 { (1..n).rev().find(|d| n % d == 0).unwrap() }
pub fn meet_again(a: u32, b: u32) -> u32 { if a % b == 0 { return a; } if b % a == 0 { return b; } let mut g = 1; for d in 2..=20 { if a % d == 0 && b % d == 0 { g = d; } } a * b / g }
