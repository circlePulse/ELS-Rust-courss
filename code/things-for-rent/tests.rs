#![allow(unused_mut)]
use exercise::{Bike, Canoe, Rental};

// A type of the test, which has only the two methods that a type has to write.
struct Sledge {
    price: u32,
}

impl Rental for Sledge {
    fn name(&self) -> String {
        String::from("sledge")
    }

    fn price_per_day(&self) -> u32 {
        self.price
    }
}

// Another one, which replaces the deposit.
struct Tent {
    deposit: u32,
}

impl Rental for Tent {
    fn name(&self) -> String {
        String::from("tent")
    }

    fn price_per_day(&self) -> u32 {
        9
    }

    fn deposit(&self) -> u32 {
        self.deposit
    }
}

fn price(per_day: u32, days: u32) -> u32 {
    let mut sum = 0;
    for day in 1..=days {
        if day % 7 != 0 {
            sum += per_day;
        }
    }
    sum
}

#[test]
fn bike_has_a_name_and_a_price() {
    for gears in [1, 3, 7, 21, 30] {
        let mut bike = Bike { gears };
        assert_eq!(bike.name(), format!("bike with {gears} gears"), "the name of a bike with {gears} gears");
        assert_eq!(bike.price_per_day(), 10 + gears, "the price per day of a bike with {gears} gears");
        assert_eq!(bike.deposit(), 50, "the deposit for a bike with {gears} gears");
    }
}

#[test]
fn canoe_has_a_name_a_price_and_its_own_deposit() {
    for seats in 1..=10 {
        let mut canoe = Canoe { seats };
        assert_eq!(canoe.name(), format!("canoe for {seats}"), "the name of a canoe with {seats} seats");
        assert_eq!(canoe.price_per_day(), 15 * seats, "the price per day of a canoe with {seats} seats");
        assert_eq!(canoe.deposit(), 200, "the deposit for a canoe with {seats} seats");
    }
}

#[test]
fn offer_for_a_bike_and_a_canoe() {
    for days in [1, 2, 6, 7, 8, 13, 14, 15, 20, 21, 30, 100, 365] {
        let (bike, canoe) = (Bike { gears: 7 }, Canoe { seats: 3 });
        assert_eq!(bike.offer(days), format!("bike with 7 gears: {} plus 50 deposit", price(17, days)), "the offer for a bike with 7 gears for {days} days");
        assert_eq!(canoe.offer(days), format!("canoe for 3: {} plus 200 deposit", price(45, days)), "the offer for a canoe with 3 seats for {days} days");
    }
}

#[test]
fn other_types_get_the_default_methods() {
    for per_day in [0, 1, 4, 80] {
        let mut sledge = Sledge { price: per_day };
        assert_eq!(sledge.deposit(), 50, "the deposit of a type that doesn't write one");
        for days in 1..=50 {
            assert_eq!(sledge.offer(days), format!("sledge: {} plus 50 deposit", price(per_day, days)), "an offer for {days} days at {per_day} per day");
        }
    }
}

#[test]
fn offer_uses_the_deposit_of_the_type() {
    for deposit in [0, 5, 50, 300] {
        let mut tent = Tent { deposit };
        assert_eq!(tent.offer(3), format!("tent: 27 plus {deposit} deposit"), "an offer for a type that replaces the deposit with {deposit}");
    }
}
