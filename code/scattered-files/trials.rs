// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: whole paths, without use
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &crate::seats::Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += crate::prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === accept: imports the function
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices::price;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === accept: braces in the use line
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::{prices, seats::Hall};

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === accept: super instead of crate
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use super::prices;
use super::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === accept: the length of the slice
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    if ages.len() as u32 > hall.size() { return None; }
    let mut sum = 0;
    for age in ages { sum += prices::price(*age); }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === accept: an iterator chain
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    (ages.len() <= hall.size() as usize).then(|| ages.iter().map(|age| prices::price(*age)).sum())
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === accept: popcorn with div_ceil
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 { people.div_ceil(2) }

// === accept: popcorn with the rest
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    if people % 2 == 0 { people / 2 } else { people / 2 + 1 }
}

// === accept: popcorn adds the rest
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 { people / 2 + people % 2 }

// === accept: popcorn in a loop
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    let mut bags = 0;
    while bags * 2 < people { bags += 1; }
    bags
}

// === accept: a module in a folder
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks/mod.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === reject: snacks inside lib.rs
pub mod prices;
pub mod seats;
pub mod tickets;
pub mod snacks {
    pub fn popcorn(people: u32) -> u32 { (people + 1) / 2 }
}
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}

// === accept: a new method for the comparison
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if !hall.has_room_for(people) {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}
// --- file: src/seats.rs
pub struct Hall {
    rows: u32,
    seats_per_row: u32,
}

impl Hall {
    pub fn new(rows: u32, seats_per_row: u32) -> Self {
        Self { rows, seats_per_row }
    }

    pub fn has_room_for(&self, people: u32) -> bool {
        people <= self.size()
    }

    /// The number of seats in the whole hall.
    pub fn size(&self) -> u32 {
        self.rows * self.seats_per_row
    }
}

// === reject: public fields
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.rows * hall.seats_per_row {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}
// --- file: src/seats.rs
pub struct Hall {
    pub rows: u32,
    pub seats_per_row: u32,
}

impl Hall {
    pub fn new(rows: u32, seats_per_row: u32) -> Self {
        Self { rows, seats_per_row }
    }

    /// The number of seats in the whole hall.
    pub fn size(&self) -> u32 {
        self.rows * self.seats_per_row
    }
}

// === reject: fields that are public in the crate
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.rows * hall.seats_per_row {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}
// --- file: src/seats.rs
pub struct Hall {
    pub(crate) rows: u32,
    pub(crate) seats_per_row: u32,
}

impl Hall {
    pub fn new(rows: u32, seats_per_row: u32) -> Self {
        Self { rows, seats_per_row }
    }

    /// The number of seats in the whole hall.
    pub fn size(&self) -> u32 {
        self.rows * self.seats_per_row
    }
}

// === reject: prices is missing in lib.rs
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === reject: snacks is missing in lib.rs
pub mod prices;
pub mod seats;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === reject: prices is private
mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === reject: snacks is private
pub mod prices;
pub mod seats;
mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === reject: a mod line in tickets.rs
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
mod prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === reject: popcorn rounds down
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 { people / 2 }

// === reject: one bag more than needed
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 { people / 2 + 1 }

// === reject: popcorn is private
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
fn popcorn(people: u32) -> u32 { (people + 1) / 2 }

// === reject: one bag for each person
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 { people }

// === reject: only the rows count
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.rows() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}
// --- file: src/seats.rs
pub struct Hall {
    rows: u32,
    seats_per_row: u32,
}

impl Hall {
    pub fn new(rows: u32, seats_per_row: u32) -> Self {
        Self { rows, seats_per_row }
    }

    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// The number of seats in the whole hall.
    pub fn size(&self) -> u32 {
        self.rows * self.seats_per_row
    }
}

// === reject: a full hall is refused
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people >= hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === reject: the check is gone
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

pub fn group_price(_hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut sum = 0;
    for age in ages { sum += prices::price(*age); }
    Some(sum)
}
// --- file: src/snacks.rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}

// === reject: popcorn in a module inside its file
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
// --- file: src/prices.rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
// --- file: src/tickets.rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
// --- file: src/snacks.rs
pub mod snacks {
    pub fn popcorn(people: u32) -> u32 { (people + 1) / 2 }
}
