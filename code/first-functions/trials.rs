// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: comparison with or equal
pub fn larger(a: i32, b: i32) -> i32 {
    if a >= b { a } else { b }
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: the function max from the library
pub fn larger(a: i32, b: i32) -> i32 {
    std::cmp::max(a, b)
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

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        return 5;
    } else if weight <= 10 {
        return 9;
    }
    return weight - 1;
}

pub fn is_leap_year(year: i32) -> bool {
    return (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: an array and its maximum
pub fn larger(a: i32, b: i32) -> i32 {
    [a, b].into_iter().max().unwrap()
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

pub fn shipping(weight: i32) -> i32 {
    match weight {
        1..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: match on what is left over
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
    match (year % 400, year % 100, year % 4) {
        (0, _, _) => true,
        (_, 0, _) => false,
        (_, _, 0) => true,
        _ => false,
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

// === accept: a base price plus the extra kilos
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    let base = if weight <= 2 { 5 } else { 9 };
    base + (weight - 10).max(0)
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: a loop that adds the extra kilos
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        return 5;
    }
    let mut price = 9;
    for _ in 10..weight {
        price += 1;
    }
    price
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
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

pub fn shipping(weight: i32) -> i32 {
    let mut price = 5;
    if weight > 2 {
        price = 9;
    }
    if weight > 10 {
        price += weight - 10;
    }
    price
}

pub fn is_leap_year(year: i32) -> bool {
    let mut leap = year % 4 == 0;
    if year % 100 == 0 {
        leap = year % 400 == 0;
    }
    leap
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let first = larger(a, b);
    larger(first, c)
}

// === accept: nested conditions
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
    if year % 4 == 0 {
        if year % 100 == 0 {
            if year % 400 == 0 { true } else { false }
        } else {
            true
        }
    } else {
        false
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: one question about centuries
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
    if year % 100 == 0 { year % 400 == 0 } else { year % 4 == 0 }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}

// === accept: a helper function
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

fn divides(year: i32, by: i32) -> bool {
    year % by == 0
}

pub fn is_leap_year(year: i32) -> bool {
    divides(year, 400) || (divides(year, 4) && !divides(year, 100))
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: divisible by 16 or not by 25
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
    year % 4 == 0 && (year % 25 != 0 || year % 16 == 0)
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

// === accept: heaviest parcels first
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight > 10 {
        9 + (weight - 10)
    } else if weight > 2 {
        9
    } else {
        5
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: other names for the parameters
pub fn larger(first: i32, second: i32) -> i32 {
    if first > second { first } else { second }
}

pub fn shipping(kilos: i32) -> i32 {
    if kilos <= 2 {
        5
    } else if kilos <= 10 {
        9
    } else {
        kilos - 1
    }
}

pub fn is_leap_year(y: i32) -> bool {
    y % 400 == 0 || y % 4 == 0 && y % 100 != 0
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: `max` as a method, range patterns, an `if` as the right operand of `%`
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % if year % 100 == 0 { 400 } else { 4 } == 0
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

pub fn shipping(weight: i32) -> i32 {
    const LIMITS: [i32; 2] = [2, 10];
    const PRICES: [i32; 3] = [5, 9, 9];
    let step = LIMITS.partition_point(|&limit| limit < weight);
    PRICES[step] + (weight - LIMITS[1]).max(0)
}

pub fn is_leap_year(year: i32) -> bool {
    // One multiplication, one mask, one comparison; correct for 0..=102_499.
    let y = year.cast_unsigned();
    y.wrapping_mul(1_073_750_999) & 3_221_352_463 <= 126_976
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

pub fn shipping(weight: i32) -> i32 {
    PRICE[weight as usize].into()
}

pub fn is_leap_year(year: i32) -> bool {
    LEAP[year as usize]
}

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

pub fn shipping(weight: i32) -> i32 {
    match weight {
        w if let Some(extra) = w.checked_sub(10) && extra > 0 => 9 + extra,
        w if let 1 | 2 = w => 5,
        _ => 9,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    match (year % 4, year % 100, year % 400) {
        (_, _, 0) => true,
        (_, 0, _) => false,
        (0, ..) => true,
        _ => false,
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

pub fn shipping(weight: i32) -> i32 {
    if weight > 10 {
        return shipping(weight - 1) + 1;
    }
    if weight > 2 {
        return 9;
    }
    5
}

pub fn is_leap_year(year: i32) -> bool {
    let leap_days_until = |y: i32| y / 4 - y / 100 + y / 400;
    leap_days_until(year) != leap_days_until(year - 1)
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

pub fn shipping(weight: i32) -> i32 {
    TARIFF
        .iter()
        .find_map(|Tier { up_to, price }| up_to.contains(&weight).then_some(*price))
        .unwrap_or_else(|| 9 + (11..=weight).count() as i32)
}

pub fn is_leap_year(year: i32) -> bool {
    [400, 100, 4]
        .into_iter()
        .position(|n| year % n == 0)
        .is_some_and(|rule| rule != 1)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: arithmetic in `i64`, prices as `f64`, the leap rule as an exclusive or
pub fn larger(a: i32, b: i32) -> i32 {
    let (a, b) = (i64::from(a), i64::from(b));
    ((a + b + (a - b).abs()) / 2) as i32
}

pub fn shipping(weight: i32) -> i32 {
    // All these values are small whole numbers, so f64 holds them exactly.
    let kilos = f64::from(weight);
    let base: f64 = if kilos < 2.5 { 5.0 } else { 9.0 };
    (base + (kilos - 10.0).clamp(0.0, f64::INFINITY)).round() as i32
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0) ^ (year % 100 == 0) ^ (year % 400 == 0)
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

pub fn shipping(weight: i32) -> i32 {
    Parcel::from(Kilos(weight)).price()
}

pub fn is_leap_year(year: i32) -> bool {
    year.by(4) && !year.by(100) || year.by(400)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: `std::cmp::max` with borrowed values, a loop with labels, the days of the year counted
pub fn larger(a: i32, b: i32) -> i32 {
    *std::cmp::max(&a, &b)
}

pub fn shipping(weight: i32) -> i32 {
    let price = 'price: {
        if weight <= 2 {
            break 'price 5;
        }
        let mut price = 9;
        let mut paid_until = 10;
        while paid_until < weight {
            paid_until += 1;
            price += 1;
        }
        price
    };
    price
}

fn days_in_february(year: i32) -> i32 {
    if year % 4 != 0 {
        28
    } else if year % 100 != 0 {
        29
    } else if year % 400 != 0 {
        28
    } else {
        29
    }
}

pub fn is_leap_year(year: i32) -> bool {
    let february = days_in_february(year);
    let days: i32 = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31].iter().sum();
    days == 366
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

pub fn shipping(weight: i32) -> i32 {
    let bill = (1..=weight).try_fold(5, |price, kilo| -> ControlFlow<i32, i32> {
        match kilo {
            1 | 2 => Continue(price),
            3 => Continue(price + 4),
            4..=10 => Continue(price),
            // From here on the rest of the price is known at once.
            _ => Break(price + (weight - 10)),
        }
    });
    match bill {
        Continue(price) | Break(price) => price,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    let text = format!("{year:04}");
    let (century, rest) = text.split_at(2);
    let relevant = if rest == "00" { century } else { rest };
    relevant.parse::<u8>().is_ok_and(|n| n.is_multiple_of(4))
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

pub fn shipping(weight: i32) -> i32 {
    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    *cache.entry(weight).or_insert_with(|| match weight {
        1..=2 => 5,
        3..=10 => 9,
        kilos => 9 + (kilos - 10),
    })
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 100 == 0 {
        LEAP_CENTURIES.binary_search(&year).is_ok()
    } else {
        year % 4 == 0
    }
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

pub fn shipping(weight: i32) -> i32 {
    let mut cost = 5;
    let mut kilo = 1;
    while kilo <= weight {
        if kilo == 3 {
            cost = 9;
        }
        if kilo > 10 {
            cost += 1;
        }
        kilo += 1;
    }
    return cost;
}

pub fn is_leap_year(year: i32) -> bool {
    let mut result = false;
    if year % 4 == 0 {
        result = true;
    }
    if year % 100 == 0 {
        result = false;
    }
    if year % 400 == 0 {
        result = true;
    }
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

pub fn shipping(weight: i32) -> i32 {
    let mut price: i32 = 0;
    if weight <= 2 {
        price = price + 5;
    } else if weight <= 10 {
        price = price + 9;
    } else {
        let extra_kilos = weight - 10;
        price = price + 9 + extra_kilos;
    }
    price
}

pub fn is_leap_year(year: i32) -> bool {
    let text: String = format!("{:04}", year);
    let century: String = text[0..2].to_string();
    let rest: String = text[2..4].to_string();
    let century_number: i32 = century.parse::<i32>().unwrap();
    let rest_number: i32 = rest.parse::<i32>().unwrap();
    if rest == "00" {
        century_number % 4 == 0
    } else {
        rest_number % 4 == 0
    }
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

pub fn shipping(weight: i32) -> i32 {
    let w: f64 = weight as f64;
    let cost: f64 = if w <= 2.0 {
        5.0
    } else if w <= 10.0 {
        9.0
    } else {
        9.0 + (w - 10.0) * 1.0
    };
    cost.round() as i32
}

pub fn is_leap_year(year: i32) -> bool {
    let year = year as f64;
    let by_4 = (year / 4.0).fract() == 0.0;
    let by_100 = (year / 100.0).fract() == 0.0;
    let by_400 = (year / 400.0).fract() == 0.0;
    (by_4 == true && by_100 == false) || by_400 == true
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

pub fn shipping(weight: i32) -> i32 {
    if (weight <= 2) {
        return 5;
    }
    else if ((weight > 2) && (weight <= 10)) {
        return 9;
    }
    else {
        return (9 + (1 * (weight - 10)));
    };
}

pub fn is_leap_year(year: i32) -> bool {
    if (((year % 4) == 0) && (((year % 100) != 0) || ((year % 400) == 0))) {
        return true;
    } else {
        return false;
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

// === accept: the functions call themselves
pub fn larger(a: i32, b: i32) -> i32 {
    if a < b { larger(b, a) } else { a }
}

pub fn shipping(weight: i32) -> i32 {
    if weight == 1 {
        return 5;
    }
    let one_less = shipping(weight - 1);
    if weight == 3 {
        one_less + 4
    } else if weight > 10 {
        one_less + 1
    } else {
        one_less
    }
}

pub fn is_leap_year(year: i32) -> bool {
    // the calendar repeats after 400 years
    if year > 400 {
        return is_leap_year(year - 400);
    }
    if year == 400 {
        return true;
    }
    year % 4 == 0 && year != 100 && year != 200 && year != 300
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: builds a price table and a list of all leap years, then looks things up
fn price_table() -> Vec<i32> {
    let mut prices: Vec<i32> = vec![0]; // place 0 is not used
    for kilo in 1..=1000 {
        if kilo <= 2 {
            prices.push(5);
        } else if kilo <= 10 {
            prices.push(9);
        } else {
            let previous = prices[prices.len() - 1];
            prices.push(previous + 1);
        }
    }
    prices
}

fn all_leap_years() -> Vec<i32> {
    let mut years = vec![];
    let mut y = 0;
    while y < 10000 {
        let whole_century = y % 100 == 0;
        if !whole_century || y % 400 == 0 {
            years.push(y);
        }
        y = y + 4;
    }
    years
}

pub fn larger(a: i32, b: i32) -> i32 {
    let numbers = [a, b];
    *numbers.iter().max().unwrap()
}

pub fn shipping(weight: i32) -> i32 {
    let table = price_table();
    let index = weight as usize;
    table[index]
}

pub fn is_leap_year(year: i32) -> bool {
    let list = all_leap_years();
    list.contains(&year)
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

pub fn shipping(weight: i32) -> i32 {
    let parcel = Parcel::new(weight);
    parcel.cost
}

pub fn is_leap_year(year: i32) -> bool {
    Year(year).days() == 366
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

pub fn shipping(weight: i32) -> i32 {
    let is_light = |w: i32| w <= 2;
    let is_heavy = |w: i32| w > 10;
    let extra = |w: i32| w - 10;
    match (is_light(weight), is_heavy(weight)) {
        (true, _) => 5,
        (false, false) => 9,
        (false, true) => 9 + extra(weight),
    }
}

pub fn is_leap_year(year: i32) -> bool {
    let can_be_divided_by = |d: i32| year % d == 0;
    // every rule turns the one before it around
    can_be_divided_by(4) ^ can_be_divided_by(100) ^ can_be_divided_by(400)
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

pub fn shipping(weight: i32) -> i32 {
    if weight < 3 {
        5
    } else if weight < 10 {
        9
    } else {
        // 10 kilos also come here, but then nothing is added
        9 + (weight - 10)
    }
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 4 != 0 {
        return false;
    }
    if year % 100 != 0 {
        return true;
    }
    if year % 400 != 0 {
        return false;
    }
    true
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

pub fn shipping(weight: i32) -> i32 {
    let mut answer = String::from("9");
    if weight <= 2 {
        answer = "5".to_string();
    }
    if weight > 10 {
        let number = weight - 10 + answer.parse::<i32>().unwrap();
        answer = format!("{}", number);
    }
    let result: i32 = answer.trim().parse().expect("not a number");
    result
}

pub fn is_leap_year(year: i32) -> bool {
    let year_text = year.to_string();
    let answer: &str;
    if year_text.ends_with("00") {
        answer = if year % 400 == 0 { "true" } else { "false" };
    } else {
        answer = if year % 4 == 0 { "true" } else { "false" };
    }
    answer.parse::<bool>().unwrap()
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: counts how many of the three numbers divide the year
pub fn larger(a: i32, b: i32) -> i32 {
    vec![a, b].into_iter().fold(i32::MIN, |acc, n| if n > acc { n } else { acc })
}

pub fn shipping(weight: i32) -> i32 {
    let kilos: Vec<i32> = (1..=weight).collect();
    let above_ten: Vec<&i32> = kilos.iter().filter(|k| **k > 10).collect();
    if kilos.len() <= 2 {
        5
    } else {
        9 + above_ten.len() as i32
    }
}

pub fn is_leap_year(year: i32) -> bool {
    let divisors = [4, 100, 400];
    let how_many = divisors.iter().filter(|d| year % *d == 0).count();
    // 0 = normal, 1 = leap, 2 = century, 3 = leap century
    how_many == 1 || how_many == 3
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

pub fn shipping(weight: i32) -> i32 {
    // above 10 kilos: 9 + weight - 10 is just weight - 1
    if weight <= 2 { 5 } else { (weight - 1).max(9) }
}

pub fn is_leap_year(year: i32) -> bool {
    // a century can be divided by 400 if it can be divided by 16
    year & 3 == 0 && (year % 25 != 0 || year & 15 == 0)
}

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

pub fn shipping(weight: i32) -> i32 {
    let mut remaining = weight;
    let mut total = 5;
    if remaining > 2 {
        total += 4;
    }
    while remaining > 10 {
        total += 1;
        remaining -= 1;
    }
    total
}

fn divides(year: i32, by: i32) -> bool {
    let whole = year / by;
    let back = whole * by;
    back == year
}

pub fn is_leap_year(year: i32) -> bool {
    if divides(year, 100) {
        divides(year, 400)
    } else {
        divides(year, 4)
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

pub fn shipping(weight: i32) -> i32 {
    let kilos: u32 = weight.try_into().unwrap();
    let above_ten: u32 = kilos.saturating_sub(10);
    let base: u32 = if (1..=2).contains(&kilos) { 5 } else { 9 };
    i32::try_from(base + above_ten).unwrap()
}

pub fn is_leap_year(year: i32) -> bool {
    let year = year as u32;
    let normal_leap = year.is_multiple_of(4) && !year.is_multiple_of(100);
    let special_leap = year.is_multiple_of(400);
    normal_leap | special_leap
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, larger(b, c))
}

// === accept: the difference between the leap days up to this year and the last one
fn leap_days_until(year: i32) -> i32 {
    year / 4 - year / 100 + year / 400
}

pub fn larger(a: i32, b: i32) -> i32 {
    let (mut small, mut big) = (a, b);
    if small > big {
        (small, big) = (big, small);
    }
    let _ = small;
    big
}

pub fn shipping(weight: i32) -> i32 {
    let prices = vec![(2, 5), (10, 9)];
    for (limit, price) in &prices {
        if weight <= *limit {
            return *price;
        }
    }
    let (last_limit, last_price) = prices[prices.len() - 1];
    last_price + (weight - last_limit)
}

pub fn is_leap_year(year: i32) -> bool {
    let days = 365 + leap_days_until(year) - leap_days_until(year - 1);
    if days == 366 { true } else { false }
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

pub fn shipping(weight: i32) -> i32 {
    match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => 9 + (weight - 10),
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}

// === accept: 10 kilos fall in the last case, which gives 9 + 0
pub fn larger(a: i32, b: i32) -> i32 {
    if a >= b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight < 3 {
        5
    } else if weight < 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 100 == 0 {
        year % 400 == 0
    } else {
        year % 4 == 0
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

// === accept: price is weight - 1 from 10 kilos on, heaviest case first
pub fn larger(a: i32, b: i32) -> i32 {
    if b < a {
        return a;
    }
    b
}

pub fn shipping(weight: i32) -> i32 {
    if weight >= 10 {
        return weight - 1;
    }
    if weight > 2 {
        return 9;
    }
    5
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 400 == 0 {
        return true;
    }
    if year % 100 == 0 {
        return false;
    }
    if year % 4 == 0 {
        return true;
    }
    false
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

pub fn shipping(weight: i32) -> i32 {
    let mut price = 5;
    if weight > 2 {
        price += 4;
    }
    let mut kilo = 11;
    while kilo <= weight {
        price += 1;
        kilo += 1;
    }
    price
}

pub fn is_leap_year(year: i32) -> bool {
    let mut leap = false;
    if year % 4 == 0 {
        leap = true;
    }
    if year % 100 == 0 {
        leap = false;
    }
    if year % 400 == 0 {
        leap = true;
    }
    leap
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: recursion, one kilo and 400 years at a time
pub fn larger(a: i32, b: i32) -> i32 {
    if a < b { larger(b, a) } else { a }
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        1 | 2 => 5,
        3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => 9,
        more => shipping(more - 1) + 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    if year > 400 {
        is_leap_year(year - 400)
    } else {
        year == 400 || year % 4 == 0 && year % 100 != 0
    }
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

pub fn shipping(weight: i32) -> i32 {
    5 + 4 * i32::from(weight > 2) + (weight - 10).max(0)
}

pub fn is_leap_year(year: i32) -> bool {
    (year & 3 == 0) & ((year % 25 != 0) | (year & 15 == 0))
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

pub fn shipping(weight: i32) -> i32 {
    let extra = if weight > 10 { weight - 10 } else { 0 };
    let base = if weight <= 2 { 5 } else { 9 };
    base + extra
}

pub fn is_leap_year(year: i32) -> bool {
    let text = year.to_string();
    if text.ends_with("00") {
        // 1900 becomes "19", 100 becomes "1"
        let century: i32 = text[..text.len() - 2].parse().unwrap();
        century % 4 == 0
    } else {
        year % 4 == 0
    }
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

fn leap_days_until(year: i32) -> i32 {
    year / 4 - year / 100 + year / 400
}

pub fn shipping(weight: i32) -> i32 {
    let mut price = 0;
    for kilo in 1..=weight {
        price += match kilo {
            1 => 5,
            3 => 4,
            k if k > 10 => 1,
            _ => 0,
        };
    }
    price
}

pub fn is_leap_year(year: i32) -> bool {
    leap_days_until(year) - leap_days_until(year - 1) == 1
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

pub fn shipping(weight: i32) -> i32 {
    assert!(weight >= 1 && weight <= 1000, "a parcel weighs 1 to 1000 kilos");
    match weight {
        1..=2 => 5,
        3..=10 => 9,
        11..=1000 => weight - 1,
        _ => unreachable!(),
    }
}

pub fn is_leap_year(year: i32) -> bool {
    if !(1..=9999).contains(&year) {
        panic!("year {year} is out of range");
    }
    matches!((year % 4, year % 100, year % 400), (0, 1.., _) | (_, _, 0))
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

pub fn shipping(weight: i32) -> i32 {
    PRICES[weight as usize]
}

pub fn is_leap_year(year: i32) -> bool {
    LEAP[year as usize % 400]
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

pub fn shipping(weight: i32) -> i32 {
    match Parcel::from(weight) {
        Parcel::Small => 5,
        Parcel::Medium => 9,
        Parcel::Large { extra } => 9 + extra,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    Year(year).has_366_days()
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

// === accept: iterators and closures instead of conditions
pub fn larger(a: i32, b: i32) -> i32 {
    [a, b].into_iter().max().unwrap()
}

pub fn shipping(weight: i32) -> i32 {
    let above = |limit: i32| (limit..weight).count() as i32;
    let base = [(2, 5), (i32::MAX, 9)]
        .iter()
        .find(|(limit, _)| weight <= *limit)
        .map(|&(_, price)| price)
        .unwrap();
    base + above(10)
}

pub fn is_leap_year(year: i32) -> bool {
    [4, 100, 400].iter().filter(|&&n| year % n == 0).count() % 2 == 1
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}

// === accept: adds up the days of the twelve months
pub fn larger(a: i32, b: i32) -> i32 {
    (a > b).then_some(a).unwrap_or(b)
}

pub fn shipping(weight: i32) -> i32 {
    let steps = [(1, 5), (3, 9)];
    let mut price = 0;
    for (from, cost) in steps {
        if weight >= from {
            price = cost;
        }
    }
    price + weight.saturating_sub(10).clamp(0, 990)
}

pub fn is_leap_year(year: i32) -> bool {
    let february = if year % 400 == 0 {
        29
    } else if year % 100 == 0 {
        28
    } else if year % 4 == 0 {
        29
    } else {
        28
    };
    let months = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    months.iter().sum::<i32>() == 366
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

pub const fn shipping(mut kilos: i32) -> i32 {
    let mut price = if kilos <= 2 { 5 } else { 9 };
    while kilos > 10 {
        kilos -= 1;
        price += 1;
    }
    return price;
}

pub const fn is_leap_year(mut y: i32) -> bool {
    if y % 100 == 0 {
        y /= 100;
    }
    return y % 4 == 0;
}

pub fn largest(x: i32, y: i32, z: i32) -> i32 {
    return larger(z, larger(x, y));
}

// === accept: works with unsigned numbers and is_multiple_of inside
pub fn larger(a: i32, b: i32) -> i32 {
    if (a as f64) < (b as f64) { b } else { a }
}

pub fn shipping(weight: i32) -> i32 {
    let weight = weight as u16;
    let price: u16 = if weight <= 2 { 5 } else { 9 + weight.saturating_sub(10) };
    price.into()
}

pub fn is_leap_year(year: i32) -> bool {
    let year = year.unsigned_abs();
    match year {
        y if y.is_multiple_of(400) => true,
        y if y.is_multiple_of(100) => false,
        y => y.is_multiple_of(4),
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === accept: largest calls itself never, but larger three times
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), larger(b, c))
}

// === accept: largest with an array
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    *[a, b, c].iter().max().unwrap()
}

// === accept: largest with the early way out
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut numbers = [a, b, c];
    numbers.sort();
    numbers[2]
}

// === accept: largest with a function inside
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

pub fn largest(mut a: i32, b: i32, c: i32) -> i32 {
    a = larger(a, b);
    a = larger(a, c);
    a
}

// === accept: by a tester: larger twice, nested
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { larger(larger(a, b), c) }

// === accept: by a tester: larger on the right
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { larger(a, larger(b, c)) }

// === accept: by a tester: with a variable and return
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(first: i32, second: i32, third: i32) -> i32 {
    let best = larger(first, second);
    return larger(best, third);
}

// === accept: by a tester: shadowing the name of a parameter
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    let a = larger(a, b);
    let a = larger(a, c);
    a
}

// === accept: by a tester: a mut parameter
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(mut a: i32, b: i32, c: i32) -> i32 { if b > a { a = b; } if c > a { a = c; } a }

// === accept: by a tester: conditions only
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c { return a; }
    if b >= c { return b; }
    c
}

// === accept: by a tester: else if with equals
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if a >= b && a >= c { a } else if b >= a && b >= c { b } else { c } }

// === accept: by a tester: method max
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { a.max(b).max(c) }

// === accept: by a tester: std::cmp::max
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
use std::cmp::max;
pub fn largest(a: i32, b: i32, c: i32) -> i32 { max(a, max(b, c)) }

// === accept: by a tester: array and iterator
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { [a, b, c].into_iter().max().unwrap() }

// === accept: by a tester: array, starting at the smallest number
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = i32::MIN; for n in [a, b, c] { if n > m { m = n; } } m }

// === accept: by a tester: sorted
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut v = vec![a, b, c]; v.sort(); v[2] }

// === accept: by a tester: a larger type
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let (a, b, c) = (a as i64, b as i64, c as i64); let m = (a + b + (a - b).abs()) / 2; ((m + c + (m - c).abs()) / 2) as i32 }

// === accept: by a tester: explicit unsugared block and labels
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let m = { let x = if a < b { b } else { a }; if x < c { c } else { x } }; m }

// === accept: by a tester: match
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { match (a > b, b > c, a > c) { (true, _, true) => a, (_, true, _) => b, _ => c } }

// === accept: by a tester: recursion
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if b > a { largest(b, a, c) } else if c > a { c } else { a } }

// === accept: by a tester: defined above the others with a comment
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
/// The largest of three.
#[inline]
pub fn largest(x: i32, y: i32, z: i32) -> i32 { *[x, y, z].iter().max().expect("three") }

// === reject: one function still missing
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
    todo!()
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger always gives the first
pub fn larger(a: i32, b: i32) -> i32 {
    if b > a { a } else { a }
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger compares without the sign
pub fn larger(a: i32, b: i32) -> i32 {
    if a.abs() > b.abs() { a } else { b }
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger adds instead
pub fn larger(a: i32, b: i32) -> i32 {
    a + b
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the limit at 10 is off by one
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 11 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the limit at 2 is off by one
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight < 2 {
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: every kilo above 2 costs extra
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 { 5 } else { 9 + weight - 3 }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: above 10 kilos there is one extra fee
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the wide case comes first
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 10 {
        9
    } else if weight <= 2 {
        5
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: and and or mixed up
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
    year % 4 == 0 && year % 100 != 0 && year % 400 == 0
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: every century is a leap year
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
    year % 4 == 0 || year % 100 == 0
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the answer is the wrong way round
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
    !(year % 4 == 0 && (year % 100 != 0 || year % 400 == 0))
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: a wrong type for the weight
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: f64) -> f64 {
    if weight <= 2.0 { 5.0 } else { 9.0 }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: it prints instead of giving back
pub fn larger(a: i32, b: i32) {
    if a > b { println!("{a}") } else { println!("{b}") }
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: only the examples from the task
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight == 14 { 13 } else { 5 }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: `binary_search` on the limits, so exactly 2 kilos cost 9
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    const LIMITS: [i32; 2] = [2, 10];
    // index of the first limit that is above the weight
    let tier = match LIMITS.binary_search(&weight) {
        Ok(found) => found + 1,
        Err(insert_at) => insert_at,
    };
    [5, 9, weight - 1][tier]
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: `%` instead of `-` for the kilos above 10, right up to 19 kilos
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => 9 + weight % 10,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 400 == 0 || (year % 4 == 0 && year % 100 != 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the extra kilos go through a `u8`, so they start again at 256
pub fn larger(a: i32, b: i32) -> i32 {
    std::cmp::max(a, b)
}

pub fn shipping(weight: i32) -> i32 {
    let base = if weight <= 2 { 5 } else { 9 };
    let extra = (weight - 10).max(0) as u8;
    base + i32::from(extra)
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: `OnceLock` keeps the first price for every later parcel
use std::sync::OnceLock;

pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    static PRICE: OnceLock<i32> = OnceLock::new();
    *PRICE.get_or_init(|| match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    })
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: an atomic price that is not set back, so only the first heavy parcel is right
use std::sync::atomic::{AtomicI32, Ordering};

static PRICE: AtomicI32 = AtomicI32::new(9);

pub fn larger(a: i32, b: i32) -> i32 {
    if a < b { b } else { a }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        return 5;
    }
    if weight <= 10 {
        return 9;
    }
    for _ in 10..weight {
        PRICE.fetch_add(1, Ordering::Relaxed);
    }
    PRICE.load(Ordering::Relaxed)
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: 5 for the first 2 kilos is forgotten as soon as the 10 kilo test comes first
pub fn larger(a: i32, b: i32) -> i32 {
    [a, b].into_iter().max().unwrap()
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 10 {
        9
    } else if weight <= 2 {
        5
    } else {
        9 + (weight - 10)
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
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

pub fn shipping(weight: i32) -> i32 {
    match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: `max_by_key` with `unsigned_abs`, so -9 counts as larger than 4
pub fn larger(a: i32, b: i32) -> i32 {
    std::cmp::max_by_key(a, b, |n| n.unsigned_abs())
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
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

pub fn shipping(weight: i32) -> i32 {
    match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the rule for 400 is missing, 2000 is not a leap year
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else {
        9 + (weight - 10).max(0)
    }
}

pub fn is_leap_year(year: i32) -> bool {
    let year = year.unsigned_abs();
    year.is_multiple_of(4) && !year.is_multiple_of(100)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: all three examples are right, but every century since 2000 is a leap year
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else {
        9 + (weight - 10).max(0)
    }
}

pub fn is_leap_year(year: i32) -> bool {
    match (year % 4, year % 100) {
        (0, 0) => year >= 2000,
        (0, _) => true,
        _ => false,
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: knows too much history, and uses the old calendar before 1583
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else {
        9 + (weight - 10).max(0)
    }
}

pub fn is_leap_year(year: i32) -> bool {
    const GREGORIAN_SINCE: i32 = 1583;
    if year < GREGORIAN_SINCE {
        return year % 4 == 0;
    }
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: `find` meets 4 before 100 and 400, so 1900 is a leap year
pub fn larger(a: i32, b: i32) -> i32 {
    std::iter::chain([a], [b]).reduce(i32::max).unwrap()
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    [(4, true), (100, false), (400, true)]
        .into_iter()
        .find(|&(n, _)| year % n == 0)
        .is_some_and(|(_, leap)| leap)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: `!year` flips the bits instead of saying "not divisible", does compile
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && !year % 100 == 0 || year % 400 == 0
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: does not compile, the match has no arm for 0 and below
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        1..=2 => 5,
        3..=10 => 9,
        11.. => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: does not compile, `is_multiple_of` exists only for unsigned numbers
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: does not compile, a semicolon after the last expression of `larger`
pub fn larger(a: i32, b: i32) -> i32 {
    std::cmp::max(a, b);
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        ..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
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

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        return 5;
    }
    if weight <= 10 {
        return 9;
    }
    return 9 + (weight - 10);
}

pub fn is_leap_year(year: i32) -> bool {
    return (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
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
    if year % 400 == 0 {
        true
    } else if year % 100 == 0 {
        false
    } else {
        year % 4 == 0
    }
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

pub fn shipping(weight: i32) -> i32 {
    let extra = if weight > 10 { weight - 10 } else { 0 };
    let base = if weight > 2 { 9 } else { 5 };
    base + extra
}

pub fn is_leap_year(year: i32) -> bool {
    let four = year % 4 == 0;
    let hundred = year % 100 == 0;
    let four_hundred = year % 400 == 0;
    four_hundred || (four && !hundred)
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

pub fn shipping(weight: i32) -> i32 {
    match weight {
        1..=2 => 5,
        3..=10 => 9,
        w => 9 + (w - 10),
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: two kilos already cost 9
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    let mut cost = 9;
    if weight < 2 {
        cost = 5;
    } else if weight > 10 {
        cost = cost + (weight - 10);
    }
    cost
}

pub fn is_leap_year(year: i32) -> bool {
    let mut leap = year % 4 == 0;
    if year % 100 == 0 {
        leap = year % 400 == 0;
    }
    leap
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the second if overwrites the price of the light parcels
pub fn larger(a: i32, b: i32) -> i32 {
    let list = [a, b];
    let result = list.iter().max();
    *result.unwrap()
}

pub fn shipping(weight: i32) -> i32 {
    let mut cost = 0;
    if weight <= 2 {
        cost = 5;
    }
    if weight <= 10 {
        cost = 9;
    }
    if weight > 10 {
        cost = 9 + (weight - 10);
    }
    cost
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 400 == 0 { return true; }
    if year % 100 == 0 { return false; }
    if year % 4 == 0 { return true; }
    false
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the loop over the extra kilos begins at 10 and adds one too many
pub fn larger(a: i32, b: i32) -> i32 {
    i32::max(a, b)
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        return 5;
    }
    let mut cost = 9;
    if weight > 10 {
        for _kilo in 10..=weight {
            cost += 1;
        }
    }
    cost
}

pub fn is_leap_year(year: i32) -> bool {
    let is_century = year.to_string().ends_with("00");
    if is_century { year % 400 == 0 } else { year % 4 == 0 }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the weight is squeezed into a u8, wrong from 256 kilos
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b {
        return a;
    } else {
        return b;
    }
}

pub fn shipping(weight: i32) -> i32 {
    // a parcel is never very heavy
    let kilos = weight as u8;
    if kilos <= 2 {
        5
    } else if kilos <= 10 {
        9
    } else {
        let extra = kilos - 10;
        9 + extra as i32
    }
}

pub fn is_leap_year(year: i32) -> bool {
    let rest_4 = year % 4;
    let rest_100 = year % 100;
    let rest_400 = year % 400;
    if rest_400 == 0 {
        return true;
    }
    rest_4 == 0 && rest_100 != 0
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the price table ends at 999 kilos
pub fn larger(a: i32, b: i32) -> i32 {
    let mut pair = vec![a, b];
    pair.sort();
    pair.reverse();
    pair[0]
}

pub fn shipping(weight: i32) -> i32 {
    let mut prices = vec![0, 5, 5, 9, 9, 9, 9, 9, 9, 9, 9];
    for kilo in 11..1000 {
        prices.push(9 + kilo - 10);
    }
    prices[weight as usize]
}

pub fn is_leap_year(year: i32) -> bool {
    let divisible = |by: i32| -> bool { year % by == 0 };
    (divisible(4) && !divisible(100)) || divisible(400)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: every parcel above ten kilos costs 13, as in the example
pub fn larger(a: i32, b: i32) -> i32 {
    let max = if a > b { a } else { b };
    max
}

pub fn shipping(weight: i32) -> i32 {
    let result: i32;
    if weight <= 2 {
        result = 5;
    } else if weight <= 10 {
        result = 9;
    } else {
        result = 13;
    }
    result
}

pub fn is_leap_year(year: i32) -> bool {
    !(year % 4 != 0 || (year % 100 == 0 && year % 400 != 0))
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the rule for 400 comes too late, 2000 is not a leap year
pub fn larger(a: i32, b: i32) -> i32 {
    if b > a {
        return b;
    }
    a
}

pub fn shipping(weight: i32) -> i32 {
    let small = weight <= 2;
    let medium = weight > 2 && weight <= 10;
    if small {
        5
    } else if medium {
        9
    } else {
        weight - 10 + 9
    }
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 100 == 0 {
        return false;
    } else if year % 400 == 0 {
        return true;
    } else if year % 4 == 0 {
        return true;
    }
    return false;
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: cuts the year at a fixed place, breaks for years below 1000
pub fn larger(a: i32, b: i32) -> i32 {
    let numbers: [i32; 2] = [a, b];
    if numbers[0] > numbers[1] { numbers[0] } else { numbers[1] }
}

pub fn shipping(weight: i32) -> i32 {
    if weight > 10 {
        9 + (weight - 10)
    } else if weight > 2 {
        9
    } else {
        5
    }
}

pub fn is_leap_year(year: i32) -> bool {
    let text = year.to_string();
    let first_half = &text[0..2];
    let second_half = &text[2..4];
    if second_half == "00" {
        first_half.parse::<i32>().unwrap() % 4 == 0
    } else {
        second_half.parse::<i32>().unwrap() % 4 == 0
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: a fixed list of centuries without a leap day, 1000 and 2500 are missing
pub fn larger(a: i32, b: i32) -> i32 {
    match a > b {
        true => a,
        false => b,
    }
}

pub fn shipping(weight: i32) -> i32 {
    let mut cost: i32 = 5;
    if weight > 2 { cost += 4; }
    if weight > 10 { cost += weight - 10; }
    cost
}

pub fn is_leap_year(year: i32) -> bool {
    let not_leap = [1700, 1800, 1900, 2100, 2200, 2300];
    if not_leap.contains(&year) {
        return false;
    }
    year % 4 == 0
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the question mark from JavaScript, does not compile
pub fn larger(a: i32, b: i32) -> i32 {
    return a > b ? a : b;
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        return 5;
    } else if weight <= 10 {
        return 9;
    } else {
        return 9 + weight - 10;
    }
}

pub fn is_leap_year(year: i32) -> bool {
    return year % 400 == 0 || (year % 4 == 0 && year % 100 != 0);
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: uses the remainder itself as true or false, does not compile
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        let extra = weight - 10;
        9 + extra
    }
}

pub fn is_leap_year(year: i32) -> bool {
    if !(year % 400) {
        return true;
    }
    if !(year % 100) {
        return false;
    }
    !(year % 4)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: a semicolon after the last value, does not compile
pub fn larger(a: i32, b: i32) -> i32 {
    let result = if a > b { a } else { b };
    result;
}

pub fn shipping(weight: i32) -> i32 {
    let base = if weight <= 2 { 5 } else { 9 };
    let extra = std::cmp::max(weight - 10, 0);
    base + extra
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 4 == 0 && year % 100 != 0 {
        true
    } else if year % 400 == 0 {
        true
    } else {
        false
    }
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger compares without the sign (2)
pub fn larger(a: i32, b: i32) -> i32 {
    if a.abs() > b.abs() { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        1..=2 => 5,
        3..=10 => 9,
        _ => weight - 1,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 400 == 0 || year % 4 == 0 && year % 100 != 0
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger compares as u32, wrong only if exactly one number is below zero
pub fn larger(a: i32, b: i32) -> i32 {
    let bigger = (a as u32).max(b as u32);
    bigger as i32
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        return 5;
    }
    if weight <= 10 {
        return 9;
    }
    9 + (weight - 10)
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 100 == 0 { year % 400 == 0 } else { year % 4 == 0 }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: larger gives 0 for two equal numbers
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else if b > a {
        b
    } else {
        0
    }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        weight - 1
    }
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 400 == 0 {
        true
    } else if year % 100 == 0 {
        false
    } else {
        year % 4 == 0
    }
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

pub fn shipping(weight: i32) -> i32 {
    match weight {
        1..=2 => 5,
        3..=10 => 9,
        _ => 9 + (weight - 10),
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && year % 100 != 0 || year % 400 == 0
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: 3 kilos still cost 5
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        1..=3 => 5,
        4..=10 => 9,
        _ => 9 + weight - 10,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 400 == 0 || (year % 4 == 0 && year % 100 != 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the extra kilos go through a u8, wrong from 266 kilos
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        let extra = (weight - 10) as u8;
        9 + extra as i32
    }
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 100 == 0 { year % 400 == 0 } else { year % 4 == 0 }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: 1000 kilos fall out of the range, only that weight is wrong
pub fn larger(a: i32, b: i32) -> i32 {
    std::cmp::max(a, b)
}

pub fn shipping(weight: i32) -> i32 {
    match weight {
        1..=2 => 5,
        3..=10 => 9,
        11..1000 => 9 + weight - 10,
        _ => 0,
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: every parcel above 10 kilos costs 13, as in the example
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        13
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: the loop counts kilo 10 too, so heavy parcels cost 1 too much
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        return 5;
    }
    let mut price = 9;
    if weight > 10 {
        for _ in 10..=weight {
            price += 1;
        }
    }
    price
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: forgets the rule for 400
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && year % 100 != 0
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: 1000 instead of 400, right for 1900 and 2000 but not for 1600
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 }
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 1000 == 0 {
        true
    } else if year % 100 == 0 {
        false
    } else {
        year % 4 == 0
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: 200 instead of 400, right for 1900, 2000 and 2100 but not for 1800
pub fn larger(a: i32, b: i32) -> i32 {
    if a >= b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 { 5 } else if weight <= 10 { 9 } else { 9 + weight - 10 }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 200 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: an extra rule for 4000 that the text does not have
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 }
}

pub fn is_leap_year(year: i32) -> bool {
    // I read that every 4000 years one leap day is left out
    if year % 4000 == 0 {
        return false;
    }
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: before 1582 every fourth year, so 1500 is wrong
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 }
}

pub fn is_leap_year(year: i32) -> bool {
    if year < 1582 {
        // the old calendar
        year % 4 == 0
    } else {
        year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: only the centuries near today are written down
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 }
}

pub fn is_leap_year(year: i32) -> bool {
    match year {
        1700 | 1800 | 1900 | 2100 | 2200 | 2300 => false,
        _ => year % 4 == 0,
    }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: cuts the year into two halves of text, panics for years below 1000
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 }
}

pub fn is_leap_year(year: i32) -> bool {
    let text = year.to_string();
    let century: i32 = text[0..2].parse().unwrap();
    let rest: i32 = text[2..4].parse().unwrap();
    if rest == 0 { century % 4 == 0 } else { rest % 4 == 0 }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: does not compile, the remainder is no bool
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 }
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 100 == 0 { year % 400 } else { year % 4 }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: does not compile, a semicolon after the last value
pub fn larger(a: i32, b: i32) -> i32 {
    let best = if a > b { a } else { b };
    best;
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}

// === reject: arithmetic instead of a comparison, too large for numbers that are far apart
pub fn larger(a: i32, b: i32) -> i32 {
    (a + b + (a - b).abs()) / 2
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

pub fn largest(a: i32, b: i32, c: i32) {
    larger(larger(a, b), c)
}

// === reject: largest with a semicolon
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c);
}

// === reject: largest with two parameters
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

pub fn largest(a: i32, b: i32) -> i32 {
    larger(a, b)
}

// === reject: largest starts at 0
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(b, c)
}

// === reject: largest gives the middle one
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a > b { larger(b, c) } else { larger(a, c) }
}

// === reject: largest adds up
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a + b + c
}

// === reject: largest with todo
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    todo!()
}

// === reject: largest with i64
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

pub fn largest(a: i64, b: i64, c: i64) -> i64 {
    a.max(b).max(c)
}

// === reject: largest finds the smallest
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.min(b).min(c)
}

// === reject: largest with parameters without types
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

pub fn largest(a, b, c) -> i32 {
    larger(larger(a, b), c)
}

// === reject: largest compares by subtraction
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a - b > 0 {
        if a - c > 0 { a } else { c }
    } else {
        if b - c > 0 { b } else { c }
    }
}

// === reject: by a tester: forgets ties
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if a > b && a > c { a } else if b > a && b > c { b } else { c } }

// === reject: by a tester: ties between the last two
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if a >= b && a >= c { a } else if b > c { b } else if c > b { c } else { a } }

// === reject: by a tester: starts at zero
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = 0; for n in [a, b, c] { if n > m { m = n } } m }

// === reject: by a tester: starts at minus one million
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = -1_000_000; for n in [a, b, c] { if n > m { m = n } } m }

// === reject: by a tester: only two of them
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, _c: i32) -> i32 { larger(a, b) }

// === reject: by a tester: the last two only
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(_a: i32, b: i32, c: i32) -> i32 { larger(b, c) }

// === reject: by a tester: independent ifs without else
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = a; if b > a { m = b } if c > a { m = c } m }

// === reject: by a tester: independent ifs, other way
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = c; if a > c { m = a } if b > c { m = b } m }

// === reject: by a tester: subtracts to compare
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let m = if a - b > 0 { a } else { b }; if m - c > 0 { m } else { c } }

// === reject: by a tester: subtracts, wrapping
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let m = if a.wrapping_sub(b) > 0 { a } else { b }; if m.wrapping_sub(c) > 0 { m } else { c } }

// === reject: by a tester: through f32
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { (a as f32).max(b as f32).max(c as f32) as i32 }

// === reject: by a tester: compares as u32
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { (a as u32).max(b as u32).max(c as u32) as i32 }

// === reject: by a tester: compares without sign
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut m = a; if b.unsigned_abs() > m.unsigned_abs() { m = b } if c.unsigned_abs() > m.unsigned_abs() { m = c } m }

// === reject: by a tester: the smallest
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { a.min(b).min(c) }

// === reject: by a tester: the middle one
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { let mut v = [a, b, c]; v.sort(); v[1] }

// === reject: by a tester: all equal gives zero
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if a == b && b == c { 0 } else { a.max(b).max(c) } }

// === reject: by a tester: through i16
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { (a as i16).max(b as i16).max(c as i16) as i32 }

// === reject: by a tester: a equals b falls through
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { if a > b { larger(a, c) } else if b > a { larger(b, c) } else { c } }

// === reject: by a tester: without pub
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
fn largest(a: i32, b: i32, c: i32) -> i32 { larger(larger(a, b), c) }

// === reject: by a tester: a semicolon at the end
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(a: i32, b: i32, c: i32) -> i32 { larger(larger(a, b), c); }

// === reject: by a tester: missing
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }

// === reject: by a tester: takes an array
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
pub fn shipping(weight: i32) -> i32 { if weight <= 2 { 5 } else if weight <= 10 { 9 } else { weight - 1 } }
pub fn is_leap_year(year: i32) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }
pub fn largest(n: [i32; 3]) -> i32 { larger(larger(n[0], n[1]), n[2]) }

// === accept: the methods that numbers bring along
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}
