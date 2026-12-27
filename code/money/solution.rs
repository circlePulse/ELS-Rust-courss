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
