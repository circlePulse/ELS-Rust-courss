// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: the sign of the leading zero with an if
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let euros = self.0 / 100;
        let cents = self.0 % 100;
        if cents < 10 {
            write!(f, "{euros}.0{cents}")
        } else {
            write!(f, "{euros}.{cents}")
        }
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === accept: two digits calculated one by one
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}{}", self.0 / 100, self.0 / 10 % 10, self.0 % 10)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === accept: inserts the point into the digits
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let digits = format!("{:03}", self.0);
        let (euros, cents) = digits.split_at(digits.len() - 2);
        write!(f, "{euros}.{cents}")
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === accept: Self for the type
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Self::Output {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === accept: derives all orders
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === accept: compares by hand
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Money(pub u32);

impl PartialOrd for Money {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === accept: full paths
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl std::fmt::Display for Money {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl std::ops::Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl std::ops::Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === accept: euros with the operator
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        self.cents() * 100
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === accept: a number on the left too
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

impl Mul<Money> for u32 {
    type Output = Money;

    fn mul(self, price: Money) -> Money {
        price * self
    }
}

// === accept: the type parameter of Add written out
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add<Money> for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === accept: multiplies in a loop
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        let mut sum = Money(0);
        for _ in 0..times {
            sum = sum + self;
        }
        sum
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: no leading zero
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: a space instead of the zero
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:2}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: a floating-point number
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", f64::from(self.0) / 100.0)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: an f32 with two digits
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.2}", self.0 as f32 / 100.0)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: a comma
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: with the name of the currency
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02} euros", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: prints the cents
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: adds only the euros
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money((self.0 / 100 + other.0 / 100) * 100)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: the product is a u32
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = u32;

    fn mul(self, times: u32) -> u32 {
        self.0 * times
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: multiplies by money
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul for Money {
    type Output = Money;

    fn mul(self, times: Money) -> Money {
        Money(self.0 * times.0)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: euros without cents
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: cents are multiplied too
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self * 100)
    }
}

// === reject: only for i32
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for i32 {
    fn euros(self) -> Money {
        Money(self as u32 * 100)
    }

    fn cents(self) -> Money {
        Money(self as u32)
    }
}

// === reject: no copies
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: the order is turned around
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Money(pub u32);

impl PartialOrd for Money {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        other.0.partial_cmp(&self.0)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}

// === reject: compares the printed texts
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl PartialOrd for Money {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.to_string().partial_cmp(&other.to_string())
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}
