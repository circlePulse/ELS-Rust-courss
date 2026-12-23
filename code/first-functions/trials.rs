// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: comparison with or equal
pub fn larger(a: i32, b: i32) -> i32 {
    if a >= b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: the function max from the library
pub fn larger(a: i32, b: i32) -> i32 {
    std::cmp::max(a, b)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let first = larger(a, b);
    larger(first, c)
}

// === accept: return with semicolons everywhere
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b {
        return a;
    } else {
        return b;
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: an array and its maximum
pub fn larger(a: i32, b: i32) -> i32 {
    [a, b].into_iter().max().unwrap()
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}

// === accept: match with ranges
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: match on what is left over
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut result = a;
    if b > result {
        result = b;
    }
    if c > result {
        result = c;
    }
    result
}

// === accept: a base price plus the extra kilos
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: a loop that adds the extra kilos
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: a result variable with mut
pub fn larger(a: i32, b: i32) -> i32 {
    let mut result = b;
    if a > result {
        result = a;
    }
    result
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let first = larger(a, b);
    larger(first, c)
}

// === accept: nested conditions
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: one question about centuries
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}

// === accept: other names for the parameters
pub fn larger(first: i32, second: i32) -> i32 {
    if first > second { first } else { second }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: `max` as a method, range patterns, an `if` as the right operand of `%`
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let first = larger(a, b);
    larger(first, c)
}

// === accept: everything is `const fn`, leap year with bit masks and 25/16 instead of 100/400
//! Crate documentation, because the file may start with it.
#![forbid(unsafe_code)]

/// The larger of the two.
#[must_use]
#[inline]
pub const fn larger(a: i32, b: i32) -> i32 {
    [a, b][(a < b) as usize]
}

/// Cost of a parcel, without any branch.
#[must_use]
pub const fn shipping(weight: i32) -> i32 {
    let over = weight.saturating_sub(10);
    5 + 4 * (weight > 2) as i32 + over * (over > 0) as i32
}

/// Every fourth year, but a century has to be divisible by 16 as well.
#[must_use]
pub const fn is_leap_year(year: i32) -> bool {
    year & 3 == 0 && (year % 25 != 0 || year & 15 == 0)
}

const _: () = assert!(shipping(14) == 13 && is_leap_year(2000) && !is_leap_year(1900));

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: the magic multiplication for leap years, `Reverse` for the larger number
use std::cmp::Reverse;

pub fn larger(a: i32, b: i32) -> i32 {
    let Reverse(big) = Reverse(a).min(Reverse(b));
    big
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}

// === accept: tables that the compiler fills in
pub fn larger(a: i32, b: i32) -> i32 {
    *[a, b].iter().max().expect("two numbers")
}

static PRICE: [u16; 1001] = {
    let mut table = [9; 1001];
    table[0] = 0;
    table[1] = 5;
    table[2] = 5;
    let mut kilos = 11;
    while kilos < table.len() {
        table[kilos] = table[kilos - 1] + 1;
        kilos += 1;
    }
    table
};

static LEAP: [bool; 10_000] = {
    let mut table = [false; 10_000];
    let mut year = 4;
    while year < 10_000 {
        table[year] = true;
        year += 4;
    }
    let mut century = 100;
    while century < 10_000 {
        table[century] = century % 400 == 0;
        century += 100;
    }
    table
};

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: `let` chains, an `if let` guard and a tuple match with the 400 case first
use std::cmp::Ordering::{Equal, Greater, Less};

pub fn larger(a: i32, b: i32) -> i32 {
    match a.cmp(&b) {
        Less => b,
        Equal | Greater => a,
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut result = a;
    if b > result {
        result = b;
    }
    if c > result {
        result = c;
    }
    result
}

// === accept: one kilo at a time by recursion, a leap year is where the number of leap days goes up
pub fn larger(a: i32, b: i32) -> i32 {
    if a < b { larger(b, a) } else { a }
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: a tariff with iterators, `then_some` and `find_map`
struct Tier {
    up_to: std::ops::RangeToInclusive<i32>,
    price: i32,
}

const TARIFF: &[Tier] = &[
    Tier { up_to: ..=2, price: 5 },
    Tier { up_to: ..=10, price: 9 },
];

pub fn larger(a: i32, b: i32) -> i32 {
    std::iter::chain([a], [b]).reduce(i32::max).unwrap()
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: arithmetic in `i64`, prices as `f64`, the leap rule as an exclusive or
pub fn larger(a: i32, b: i32) -> i32 {
    let (a, b) = (i64::from(a), i64::from(b));
    ((a + b + (a - b).abs()) / 2) as i32
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let first = larger(a, b);
    larger(first, c)
}

// === accept: an extension trait, an enum made with `From`, and the last one of a `BTreeSet`
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Kilos(i32);

#[derive(Debug, Clone, Copy)]
enum Parcel {
    Small,
    Medium,
    Heavy { extra: Kilos },
}

impl From<Kilos> for Parcel {
    fn from(Kilos(weight): Kilos) -> Self {
        match weight {
            i32::MIN..=2 => Self::Small,
            3..11 => Self::Medium,
            11.. => Self::Heavy { extra: Kilos(weight - 10) },
        }
    }
}

impl Parcel {
    fn price(self) -> i32 {
        match self {
            Self::Small => 5,
            Self::Medium => 9,
            Self::Heavy { extra: Kilos(extra) } => 9 + extra,
        }
    }
}

trait Divisible {
    fn by(self, n: u32) -> bool;
}

impl Divisible for i32 {
    fn by(self, n: u32) -> bool {
        self.unsigned_abs().is_multiple_of(n)
    }
}

pub fn larger(a: i32, b: i32) -> i32 {
    let Some(last) = BTreeSet::from([a, b]).pop_last() else {
        unreachable!("the set has one or two members")
    };
    last
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: `std::cmp::max` with borrowed values, a loop with labels, the days of the year counted
pub fn larger(a: i32, b: i32) -> i32 {
    *std::cmp::max(&a, &b)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}

// === accept: strange layout, mutable parameters, `return` everywhere, output on stderr and stdout
pub fn larger (mut a : i32
             , b : i32) -> i32
{ if b > a { a = b ; } ; return a ; }

        pub fn shipping(mut weight: i32) -> i32 {
    println!("shipping({weight})"); eprintln!("the weight is {weight:>5} kg");
            weight
                -= 10
                ;
                    if weight <= -8 { return 5 }   // 2 - 10
    if weight <= /* 10 - 10 */ 0 { return 9 }
return 9 + weight; }

pub fn is_leap_year(year:i32)->bool{if year%400==0{return true}else if year%100==0{return false};if year%4==0{return true;}else{return!true;}}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: `ControlFlow`, `abs_diff` and a year written as text
use std::ops::ControlFlow::{self, Break, Continue};

pub fn larger(a: i32, b: i32) -> i32 {
    if a < b { a.strict_add_unsigned(a.abs_diff(b)) } else { a }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut result = a;
    if b > result {
        result = b;
    }
    if c > result {
        result = c;
    }
    result
}

// === accept: function pointers and closures in statics, a cache that stays filled between two calls
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

static LARGER: fn(i32, i32) -> i32 = |a, b| if a >= b { a } else { b };

static CACHE: LazyLock<Mutex<HashMap<i32, i32>>> = LazyLock::new(Mutex::default);

static LEAP_CENTURIES: LazyLock<Vec<i32>> = LazyLock::new(|| (0..=9999).step_by(400).collect());

pub fn larger(a: i32, b: i32) -> i32 {
    LARGER(a, b)
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: functions made by a macro, `Option` ordering, own tests in the same file
macro_rules! functions {
    ($($(#[$meta:meta])* $name:ident($($arg:ident),+) -> $out:ty = $body:expr;)+) => {
        $($(#[$meta])* pub fn $name($($arg: i32),+) -> $out { $body })+
    };
}

functions! {
    /// `None` is smaller than every `Some`, so this is never `None`.
    larger(a, b) -> i32 = None.max(Some(a)).max(Some(b)).unwrap_or_default();
    shipping(weight) -> i32 = weight.clamp(10, i32::MAX) - 1 - 4 * i32::from(weight < 3);
    is_leap_year(year) -> bool = !(year % 4 != 0 || year % 100 == 0 && year % 400 != 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(larger(3, 3), 3);
        assert_eq!(shipping(14), 13);
        assert!([2024, 2000].into_iter().all(is_leap_year));
        assert!(!is_leap_year(1900));
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: `no_std`, a private module with re-exports, only remainders of remainders
#![no_std]

mod answers {
    use core::hint::select_unpredictable;

    pub fn larger(a: i32, b: i32) -> i32 {
        select_unpredictable(b > a, b, a)
    }

    pub fn shipping(weight: i32) -> i32 {
        let (small, normal) = (weight <= 2, weight <= 10);
        match (small, normal) {
            (true, _) => 5,
            (false, true) => 9,
            (false, false) => weight.strict_sub(1),
        }
    }

    pub fn is_leap_year(year: i32) -> bool {
        let in_cycle = year % 400;
        in_cycle == 0 || in_cycle % 4 == 0 && ![100, 200, 300].contains(&in_cycle)
    }
}

pub use answers::*;

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let first = larger(a, b);
    larger(first, c)
}

// === accept: sorts a list to find the larger one, counts the price up kilo by kilo
pub fn larger(a: i32, b: i32) -> i32 {
    // in python: sorted([a, b])[-1]
    let mut list = Vec::new();
    list.push(a);
    list.push(b);
    list.sort();
    let last_index = list.len() - 1;
    let result = list[last_index];
    return result;
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: works on the year as four characters of text
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b {
        return a;
    }
    return b;
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}

// === accept: calculates everything with f64, like a JavaScript number
pub fn larger(a: i32, b: i32) -> i32 {
    let x = a as f64;
    let y = b as f64;
    let max = f64::max(x, y);
    max as i32
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: round brackets and semicolons everywhere, as in JavaScript
pub fn larger(a: i32, b: i32) -> i32 {
    if (a >= b) {
        return (a);
    } else {
        return (b);
    };
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut result = a;
    if b > result {
        result = b;
    }
    if c > result {
        result = c;
    }
    result
}

// === accept: builds a price table and a list of all leap years, then looks things up
pub fn larger(a: i32, b: i32) -> i32 {
    let numbers = [a, b];
    *numbers.iter().max().unwrap()
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: a struct with methods for each function, as with classes
struct Pair {
    first: i32,
    second: i32,
}

impl Pair {
    fn new(first: i32, second: i32) -> Pair {
        Pair { first: first, second: second }
    }

    fn get_larger(&self) -> i32 {
        if self.first > self.second { self.first } else { self.second }
    }
}

struct Parcel {
    weight: i32,
    cost: i32,
}

impl Parcel {
    fn new(weight: i32) -> Self {
        let mut parcel = Parcel { weight: weight, cost: 0 };
        parcel.calculate();
        parcel
    }

    fn calculate(&mut self) {
        self.cost = 9;
        if self.weight <= 2 {
            self.cost = 5;
        }
        if self.weight > 10 {
            self.cost += self.weight - 10;
        }
    }
}

struct Year(i32);

impl Year {
    fn days(&self) -> i32 {
        let mut days = 365;
        if self.0 % 4 == 0 { days += 1; }
        if self.0 % 100 == 0 { days -= 1; }
        if self.0 % 400 == 0 { days += 1; }
        days
    }
}

pub fn larger(a: i32, b: i32) -> i32 {
    let pair = Pair::new(a, b);
    pair.get_larger()
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let first = larger(a, b);
    larger(first, c)
}

// === accept: small closures as in JavaScript, with the leap rules joined by ^
pub fn larger(a: i32, b: i32) -> i32 {
    let max = |x: i32, y: i32| -> i32 { if x > y { x } else { y } };
    max(a, b)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: the limit of ten kilos is written with <, which gives the same price
pub fn larger(a: i32, b: i32) -> i32 {
    let mut biggest = a;
    if b > biggest {
        biggest = b;
    }
    biggest
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}

// === accept: the price is put together as text and then parsed
pub fn larger(a: i32, b: i32) -> i32 {
    let a_text = a.to_string();
    let b_text = b.to_string();
    let a_again: i64 = a_text.parse().unwrap();
    let b_again: i64 = b_text.parse().unwrap();
    let answer: i64 = if a_again > b_again { a_again } else { b_again };
    answer.to_string().parse::<i32>().unwrap()
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: counts how many of the three numbers divide the year
pub fn larger(a: i32, b: i32) -> i32 {
    vec![a, b].into_iter().fold(i32::MIN, |acc, n| if n > acc { n } else { acc })
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut result = a;
    if b > result {
        result = b;
    }
    if c > result {
        result = c;
    }
    result
}

// === accept: debug output, a main function and own tests are still in the file
pub fn larger(a: i32, b: i32) -> i32 {
    println!("larger got {} and {}", a, b);
    let result = std::cmp::max(a, b);
    println!("result: {result}");
    result
}

pub fn shipping(weight: i32) -> i32 {
    let cost = match weight {
        1 | 2 => 5,
        3..=10 => 9,
        _ => 9 + weight - 10,
    };
    println!("{} kg -> {}", weight, cost);
    cost
}

pub fn is_leap_year(year: i32) -> bool {
    let remainders = (year % 4, year % 100, year % 400);
    println!("{:?}", remainders);
    match remainders {
        (_, _, 0) => true,
        (_, 0, _) => false,
        (0, _, _) => true,
        _ => false,
    }
}

#[allow(dead_code)]
fn main() {
    println!("{}", larger(1, 2));
    println!("{}", shipping(14));
    println!("{}", is_leap_year(2024));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(larger(3, 3), 3);
        assert_eq!(shipping(14), 13);
        assert!(is_leap_year(2000));
        assert!(!is_leap_year(1900));
    }
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: shorter prices with max, and leap years with bits
pub fn larger(a: i32, b: i32) -> i32 { a.max(b) }

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: checks with whole division whether something is left over
pub fn larger(a: i32, b: i32) -> i32 {
    match a.cmp(&b) {
        std::cmp::Ordering::Less => b,
        std::cmp::Ordering::Equal => a,
        std::cmp::Ordering::Greater => a,
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let first = larger(a, b);
    larger(first, c)
}

// === accept: Option and unsigned numbers, with subtraction that stops at zero
pub fn larger(a: i32, b: i32) -> i32 {
    let mut winner: Option<i32> = None;
    for candidate in [a, b] {
        match winner {
            None => winner = Some(candidate),
            Some(current) => {
                if candidate > current {
                    winner = Some(candidate);
                }
            }
        }
    }
    winner.unwrap()
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: the difference between the leap days up to this year and the last one
pub fn larger(a: i32, b: i32) -> i32 {
    let (mut small, mut big) = (a, b);
    if small > big {
        (small, big) = (big, small);
    }
    let _ = small;
    big
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}

// === accept: std max, a match on ranges, one bool expression
use std::cmp::max;

pub fn larger(a: i32, b: i32) -> i32 {
    max(a, b)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: 10 kilos fall in the last case, which gives 9 + 0
pub fn larger(a: i32, b: i32) -> i32 {
    if a >= b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut result = a;
    if b > result {
        result = b;
    }
    if c > result {
        result = c;
    }
    result
}

// === accept: price is weight - 1 from 10 kilos on, heaviest case first
pub fn larger(a: i32, b: i32) -> i32 {
    if b < a {
        return a;
    }
    b
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: sorts two numbers, adds the extra kilos in a loop
pub fn larger(a: i32, b: i32) -> i32 {
    let mut both = [a, b];
    both.sort();
    both[1]
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: recursion, one kilo and 400 years at a time
pub fn larger(a: i32, b: i32) -> i32 {
    if a < b { larger(b, a) } else { a }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let first = larger(a, b);
    larger(first, c)
}

// === accept: everything on one line, almost no spaces
pub fn larger(a:i32,b:i32)->i32{if a>b{a}else{b}}pub fn shipping(weight:i32)->i32{if weight<=2{5}else if weight<=10{9}else{weight-1}}pub fn is_leap_year(year:i32)->bool{year%4==0&&year%100!=0||year%400==0}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: no if at all, bools become numbers, bit masks
pub fn larger(a: i32, b: i32) -> i32 {
    a * (a >= b) as i32 + b * (b > a) as i32
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}

// === accept: looks at the year as text
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: counts the leap days before and after the year
pub fn larger(a: i32, b: i32) -> i32 {
    // in i64, so that nothing can overflow
    let (a, b) = (a as i64, b as i64);
    ((a + b + (a - b).abs()) / 2) as i32
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut result = a;
    if b > result {
        result = b;
    }
    if c > result {
        result = c;
    }
    result
}

// === accept: panics for weights and years that are never given
pub fn larger(a: i32, b: i32) -> i32 {
    match a.cmp(&b) {
        std::cmp::Ordering::Less => b,
        std::cmp::Ordering::Equal => a,
        std::cmp::Ordering::Greater => a,
    }
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: tables that are made at compile time
const PRICES: [i32; 1001] = {
    let mut table = [0; 1001];
    let mut kilo = 1;
    while kilo <= 1000 {
        table[kilo] = if kilo <= 2 { 5 } else if kilo <= 10 { 9 } else { kilo as i32 - 1 };
        kilo += 1;
    }
    table
};

static LEAP: [bool; 400] = {
    let mut table = [false; 400];
    let mut year = 0;
    while year < 400 {
        table[year] = year % 4 == 0;
        year += 1;
    }
    table[100] = false;
    table[200] = false;
    table[300] = false;
    table
};

pub fn larger(a: i32, b: i32) -> i32 {
    [b, a][usize::from(a > b)]
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: an enum, a struct and a trait do the work
enum Parcel {
    Small,
    Medium,
    Large { extra: i32 },
}

impl From<i32> for Parcel {
    fn from(weight: i32) -> Self {
        match weight {
            w if w <= 2 => Parcel::Small,
            w if w <= 10 => Parcel::Medium,
            w => Parcel::Large { extra: w - 10 },
        }
    }
}

struct Year(i32);

trait Leap {
    fn divides(&self, by: i32) -> bool;
    fn has_366_days(&self) -> bool {
        self.divides(400) || (self.divides(4) && !self.divides(100))
    }
}

impl Leap for Year {
    fn divides(&self, by: i32) -> bool {
        self.0 % by == 0
    }
}

fn biggest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut best = list[0];
    for &item in list {
        if item > best {
            best = item;
        }
    }
    best
}

pub fn larger(a: i32, b: i32) -> i32 {
    biggest(&[a, b])
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let first = larger(a, b);
    larger(first, c)
}

// === accept: the words todo!() in a comment, prints, a main and own tests
//! My solution.
// The start had todo!() here three times.

/// todo!() is gone
pub fn larger(a: i32, b: i32) -> i32 {
    println!("larger: {a} and {b}");
    if a > b {
        a
    } else {
        b
    }
}

pub fn shipping(weight: i32) -> i32 {
    /* todo!() */
    let price;
    if weight <= 2 {
        price = 5;
    } else if weight <= 10 {
        price = 9;
    } else {
        price = 9 + (weight - 10) * 1;
    }
    println!("{weight} kilos cost {price}");
    price
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 4 != 0 { false }
    else if year % 100 != 0 { true }
    else if year % 400 != 0 { false }
    else { true }
}

fn main() {
    println!("{}", larger(1, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works() {
        assert_eq!(larger(1, 2), 2);
        assert_eq!(shipping(14), 13);
        assert!(is_leap_year(2024));
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: adds up the days of the twelve months
pub fn larger(a: i32, b: i32) -> i32 {
    (a > b).then_some(a).unwrap_or(b)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: the functions live in private modules and are re-exported
#![allow(dead_code)]

mod numbers {
    pub fn larger(a: i32, b: i32) -> i32 {
        i32::max(a, b)
    }
    pub(super) fn divides(small: i32, big: i32) -> bool {
        big / small * small == big
    }
}

mod post {
    const SMALL: i32 = 5;
    const MEDIUM: i32 = 9;

    pub fn shipping(weight: i32) -> i32 {
        if weight <= 2 { SMALL } else { MEDIUM.max(weight - 1) }
    }
}

pub use numbers::larger;
pub use post::shipping;

pub fn is_leap_year(year: i32) -> bool {
    use numbers::divides;
    divides(4, year) && !divides(100, year) || divides(400, year)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut result = a;
    if b > result {
        result = b;
    }
    if c > result {
        result = c;
    }
    result
}

// === accept: other parameter names, mut parameters, const fn, only return statements
pub const fn larger(mut x: i32, y: i32) -> i32 {
    if y > x {
        x = y;
    }
    return x;
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: works with unsigned numbers and is_multiple_of inside
pub fn larger(a: i32, b: i32) -> i32 {
    if (a as f64) < (b as f64) { b } else { a }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: largest calls itself never, but larger three times
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), larger(b, c))
}

// === accept: largest with an array
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let numbers = [a, b, c];
    let mut result = numbers[0];
    for number in numbers {
        result = larger(result, number);
    }
    result
}

// === accept: largest with nested conditions
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a > b {
        if a > c { a } else { c }
    } else {
        if b > c { b } else { c }
    }
}

// === accept: largest with >= and else if
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else if b >= a && b >= c {
        b
    } else {
        c
    }
}

// === accept: largest with the maximum of a list
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    *[a, b, c].iter().max().unwrap()
}

// === accept: largest with the early way out
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if c > a && c > b {
        return c;
    }
    larger(a, b)
}

// === accept: largest with sorted numbers
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut numbers = [a, b, c];
    numbers.sort();
    numbers[2]
}

// === accept: largest with a function inside
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    fn of_two(x: i32, y: i32) -> i32 {
        if x < y { y } else { x }
    }
    of_two(of_two(a, b), c)
}

// === accept: largest with changed parameters
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(mut a: i32, b: i32, c: i32) -> i32 {
    a = larger(a, b);
    a = larger(a, c);
    a
}

// === accept: by a tester: with a variable and return
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(first: i32, second: i32, third: i32) -> i32 {
    let best = larger(first, second);
    return larger(best, third);
}

// === accept: by a tester: shadowing the name of a parameter
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let a = larger(a, b);
    let a = larger(a, c);
    a
}

// === accept: by a tester: a mut parameter
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(mut a: i32, b: i32, c: i32) -> i32 { if b > a { a = b; } if c > a { a = c; } a }

// === accept: by a tester: conditions only
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c { return a; }
    if b >= c { return b; }
    c
}

// === accept: by a tester: std::cmp::max
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
use std::cmp::max;
pub fn largest(a: i32, b: i32, c: i32) -> i32 { max(a, max(b, c)) }

// === accept: by a tester: array and iterator
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { [a, b, c].into_iter().max().unwrap() }

// === accept: by a tester: array, starting at the smallest number
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = i32::MIN; for n in [a, b, c] { if n > m { m = n; } } m }

// === accept: by a tester: sorted
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut v = vec![a, b, c]; v.sort(); v[2] }

// === accept: by a tester: a larger type
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let (a, b, c) = (a as i64, b as i64, c as i64); let m = (a + b + (a - b).abs()) / 2; ((m + c + (m - c).abs()) / 2) as i32 }

// === accept: by a tester: explicit unsugared block and labels
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let m = { let x = if a < b { b } else { a }; if x < c { c } else { x } }; m }

// === accept: by a tester: match
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { match (a > b, b > c, a > c) { (true, _, true) => a, (_, true, _) => b, _ => c } }

// === accept: by a tester: recursion
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if b > a { largest(b, a, c) } else if c > a { c } else { a } }

// === accept: by a tester: defined above the others with a comment
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
/// The largest of three.
#[inline]
pub fn largest(x: i32, y: i32, z: i32) -> i32 { *[x, y, z].iter().max().expect("three") }

// === reject: larger always gives the first
pub fn larger(a: i32, b: i32) -> i32 {
    if b > a { a } else { a }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger gives 0 for equal numbers
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else if b > a {
        b
    } else {
        0
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger compares without the sign
pub fn larger(a: i32, b: i32) -> i32 {
    if a.abs() > b.abs() { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger adds instead
pub fn larger(a: i32, b: i32) -> i32 {
    a + b
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: it prints instead of giving back
pub fn larger(a: i32, b: i32) {
    if a > b { println!("{a}") } else { println!("{b}") }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the larger number starts from 0, wrong when both are below zero
pub fn larger(a: i32, b: i32) -> i32 {
    let mut best = 0;
    for number in [a, b] {
        if number > best {
            best = number;
        }
    }
    best
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: `max_by_key` with `unsigned_abs`, so -9 counts as larger than 4
pub fn larger(a: i32, b: i32) -> i32 {
    std::cmp::max_by_key(a, b, |n| n.unsigned_abs())
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: two equal numbers are treated as impossible
use std::cmp::Ordering;

pub fn larger(a: i32, b: i32) -> i32 {
    match a.cmp(&b) {
        Ordering::Greater => a,
        Ordering::Less => b,
        Ordering::Equal => unreachable!("one of them has to be larger"),
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: does not compile, a semicolon after the last expression of `larger`
pub fn larger(a: i32, b: i32) -> i32 {
    std::cmp::max(a, b);
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger gives 0 if both numbers are equal
pub fn larger(a: i32, b: i32) -> i32 {
    let mut result = 0;
    if a > b {
        result = a;
    }
    if b > a {
        result = b;
    }
    return result;
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger starts its search at 0, wrong if both are negative
pub fn larger(a: i32, b: i32) -> i32 {
    let numbers = vec![a, b];
    let mut biggest = 0;
    for number in numbers {
        if number > biggest {
            biggest = number;
        }
    }
    biggest
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger compares the numbers as text, so 9 is larger than 10
pub fn larger(a: i32, b: i32) -> i32 {
    let a_text = a.to_string();
    let b_text = b.to_string();
    if a_text > b_text {
        a_text.parse().unwrap()
    } else {
        b_text.parse().unwrap()
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger goes by the distance from zero
pub fn larger(a: i32, b: i32) -> i32 {
    let size_a = (a as i64).abs();
    let size_b = (b as i64).abs();
    if size_a > size_b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the question mark from JavaScript, does not compile
pub fn larger(a: i32, b: i32) -> i32 {
    return a > b ? a : b;
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: a semicolon after the last value, does not compile
pub fn larger(a: i32, b: i32) -> i32 {
    let result = if a > b { a } else { b };
    result;
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger starts from 0, wrong if both numbers are below zero
pub fn larger(a: i32, b: i32) -> i32 {
    let mut best = 0;
    if a > best {
        best = a;
    }
    if b > best {
        best = b;
    }
    best
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger compares as u32, wrong only if exactly one number is below zero
pub fn larger(a: i32, b: i32) -> i32 {
    let bigger = (a as u32).max(b as u32);
    bigger as i32
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger still knows the largest number of earlier calls
use std::sync::atomic::{AtomicI32, Ordering};

static BEST: AtomicI32 = AtomicI32::new(i32::MIN);

pub fn larger(a: i32, b: i32) -> i32 {
    BEST.fetch_max(a, Ordering::SeqCst);
    BEST.fetch_max(b, Ordering::SeqCst);
    BEST.load(Ordering::SeqCst)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: does not compile, a semicolon after the last value
pub fn larger(a: i32, b: i32) -> i32 {
    let best = if a > b { a } else { b };
    best;
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: arithmetic instead of a comparison, too large for numbers that are far apart
pub fn larger(a: i32, b: i32) -> i32 {
    (a + b + (a - b).abs()) / 2
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: largest is missing
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn helper() -> i32 {
    0
}

// === reject: largest has another name
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest_of_three(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: largest without a result type
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) {
    larger(larger(a, b), c)
}

// === reject: largest with a semicolon
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c);
}

// === reject: largest with two parameters
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32) -> i32 {
    larger(a, b)
}

// === reject: largest starts at 0
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut result = 0;
    if a > result {
        result = a;
    }
    if b > result {
        result = b;
    }
    if c > result {
        result = c;
    }
    result
}

// === reject: largest leaves out the first
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(b, c)
}

// === reject: largest gives the middle one
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a > b { larger(b, c) } else { larger(a, c) }
}

// === reject: largest adds up
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a + b + c
}

// === reject: largest with todo
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    todo!()
}

// === reject: largest with i64
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i64, b: i64, c: i64) -> i64 {
    a.max(b).max(c)
}

// === reject: largest finds the smallest
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.min(b).min(c)
}

// === reject: largest with parameters without types
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a, b, c) -> i32 {
    larger(larger(a, b), c)
}

// === reject: largest compares by subtraction
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a - b > 0 {
        if a - c > 0 { a } else { c }
    } else {
        if b - c > 0 { b } else { c }
    }
}

// === reject: by a tester: forgets ties
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if a > b && a > c { a } else if b > a && b > c { b } else { c } }

// === reject: by a tester: ties between the last two
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if a >= b && a >= c { a } else if b > c { b } else if c > b { c } else { a } }

// === reject: by a tester: starts at zero
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = 0; for n in [a, b, c] { if n > m { m = n } } m }

// === reject: by a tester: starts at minus one million
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = -1_000_000; for n in [a, b, c] { if n > m { m = n } } m }

// === reject: by a tester: only two of them
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, _c: i32) -> i32 { larger(a, b) }

// === reject: by a tester: the last two only
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(_a: i32, b: i32, c: i32) -> i32 { larger(b, c) }

// === reject: by a tester: independent ifs without else
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = a; if b > a { m = b } if c > a { m = c } m }

// === reject: by a tester: independent ifs, other way
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = c; if a > c { m = a } if b > c { m = b } m }

// === reject: by a tester: subtracts to compare
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let m = if a - b > 0 { a } else { b }; if m - c > 0 { m } else { c } }

// === reject: by a tester: subtracts, wrapping
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let m = if a.wrapping_sub(b) > 0 { a } else { b }; if m.wrapping_sub(c) > 0 { m } else { c } }

// === reject: by a tester: through f32
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { (a as f32).max(b as f32).max(c as f32) as i32 }

// === reject: by a tester: compares as u32
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { (a as u32).max(b as u32).max(c as u32) as i32 }

// === reject: by a tester: compares without sign
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = a; if b.unsigned_abs() > m.unsigned_abs() { m = b } if c.unsigned_abs() > m.unsigned_abs() { m = c } m }

// === reject: by a tester: the middle one
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut v = [a, b, c]; v.sort(); v[1] }

// === reject: by a tester: all equal gives zero
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if a == b && b == c { 0 } else { a.max(b).max(c) } }

// === reject: by a tester: through i16
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { (a as i16).max(b as i16).max(c as i16) as i32 }

// === reject: by a tester: a equals b falls through
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if a > b { larger(a, c) } else if b > a { larger(b, c) } else { c } }

// === reject: by a tester: without pub
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
fn largest(a: i32, b: i32, c: i32) -> i32 { larger(larger(a, b), c) }

// === reject: by a tester: missing
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }

// === reject: by a tester: takes an array
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn largest(n: [i32; 3]) -> i32 { larger(larger(n[0], n[1]), n[2]) }
