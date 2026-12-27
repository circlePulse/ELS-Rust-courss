// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a loop over the days
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let mut price = 0;
        for day in 1..=days {
            if day % 7 != 0 {
                price += self.price_per_day();
            }
        }
        format!("{}: {price} plus {} deposit", self.name(), self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === accept: weeks and the rest
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let weeks = days / 7;
        let rest = days % 7;
        let paid = weeks * 6 + rest;
        format!("{}: {} plus {} deposit", self.name(), paid * self.price_per_day(), self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === accept: subtracts the free days from the price
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = days * self.price_per_day() - days / 7 * self.price_per_day();
        format!("{}: {price} plus {} deposit", self.name(), self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === accept: one more method for the price
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn price(&self, days: u32) -> u32 {
        (days - days / 7) * self.price_per_day()
    }

    fn offer(&self, days: u32) -> String {
        format!("{}: {} plus {} deposit", self.name(), self.price(days), self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === accept: a function outside of the trait
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        format!("{}: {} plus {} deposit", self.name(), price(self.price_per_day(), days), self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

fn price(per_day: u32, days: u32) -> u32 {
    per_day * (days - days / 7)
}

// === accept: builds the text step by step
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let mut text = self.name();
        text.push_str(": ");
        text.push_str(&(self.price_per_day() * (days - days / 7)).to_string());
        text += &format!(" plus {} deposit", self.deposit());
        text
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === accept: the types come first
pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

// === accept: derives on the types
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === accept: the bike writes the usual deposit too
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }

    fn deposit(&self) -> u32 {
        50
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === accept: constants
const DEPOSIT: u32 = 50;

pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        DEPOSIT
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === accept: a multiplication the other way round
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        self.gears + 10
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        self.seats * 15
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: no day is free
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * days;
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: only the first seventh day is free
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let paid = if days >= 7 { days - 1 } else { days };
        format!("{}: {} plus {} deposit", self.name(), self.price_per_day() * paid, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: free after the seventh day
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - (days - 1) / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: one free day in eight
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 8);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: the deposit of the canoe is the usual one
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }
}

// === reject: offer always writes 50
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, 50)
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: the deposit is added to the price
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price + self.deposit(), self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: deposit isn't a default method
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32;

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }

    fn deposit(&self) -> u32 {
        50
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: the gears are multiplied
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 * self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: the canoe has one price for all sizes
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: the name without the number
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        String::from("canoe")
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: a full stop at the end
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit.", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === reject: a week costs seven days, but the eighth is free
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 8 - days / 14);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}

// === accept: one gear, without the s
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;
    fn deposit(&self) -> u32 {
        50
    }
    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        if self.gears == 1 {
            return String::from("bike with 1 gear");
        }
        format!("bike with {} gears", self.gears)
    }
    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }
    fn price_per_day(&self) -> u32 {
        self.seats * 15
    }
    fn deposit(&self) -> u32 {
        200
    }
}
