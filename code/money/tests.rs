#![allow(unused_mut)]
use exercise::{Money, ToMoney};

#[test]
fn money_prints_euros_and_two_digits_for_the_cents() {
    for (cents, expected) in [(0, "0.00"), (1, "0.01"), (9, "0.09"), (10, "0.10"), (99, "0.99"), (100, "1.00"), (101, "1.01"), (405, "4.05"), (450, "4.50"), (1999, "19.99"), (10_000, "100.00"), (100_005, "1000.05"), (99_999_999, "999999.99"), (u32::MAX, "42949672.95")] {
        assert_eq!(Money(cents).to_string(), expected, "Money({cents}) printed with {{}}");
    }
    assert_eq!(format!("{} and {}", Money(5), Money(720)), "0.05 and 7.20", "two amounts in one text");
}

#[test]
fn money_can_be_added() {
    for a in [0, 1, 50, 99, 100, 405, 123_456] {
        for b in [0, 1, 50, 99, 100, 405, 123_456] {
            let sum: Money = Money(a) + Money(b);
            assert_eq!(sum, Money(a + b), "Money({a}) + Money({b})");
        }
    }
    let ticket = Money(405);
    assert_eq!(ticket + ticket + Money(90), Money(900), "Money(405) + Money(405) + Money(90)");
}

#[test]
fn money_can_be_multiplied_by_a_number() {
    for cents in [0, 1, 33, 99, 100, 405, 2_000] {
        for times in [0, 1, 2, 3, 10, 101, 1_000] {
            let product: Money = Money(cents) * times;
            assert_eq!(product, Money(cents * times), "Money({cents}) * {times}");
        }
    }
    assert_eq!(Money(405) * 3 + Money(5), Money(1220), "Money(405) * 3 + Money(5)");
}

#[test]
fn money_can_be_compared_and_copied() {
    let price = Money(405);
    let copy = price;
    assert_eq!(price, copy, "a copy of an amount");
    assert!(price != Money(406), "Money(405) != Money(406)");
    for (a, b) in [(0, 1), (99, 100), (405, 450), (199, 1000), (900, 1000)] {
        assert!(Money(a) < Money(b), "Money({a}) < Money({b})");
        assert!(Money(b) > Money(a), "Money({b}) > Money({a})");
        assert!(!(Money(a) < Money(a)), "Money({a}) isn't less than itself");
    }
}

#[test]
fn euros_and_cents_turn_a_number_into_money() {
    for n in [0u32, 1, 3, 10, 99, 250, 40_000] {
        assert_eq!(n.euros(), Money(n * 100), "{n}.euros()");
        assert_eq!(n.cents(), Money(n), "{n}.cents()");
    }
    assert_eq!(3.euros() + 50.cents(), Money(350), "3.euros() + 50.cents()");
    assert_eq!((4.euros() * 2 + 5.cents()).to_string(), "8.05", "4.euros() * 2 + 5.cents(), printed");
}
