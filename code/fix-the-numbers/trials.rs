// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: f64::from instead of as
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = f64::from(adults) * adult_price + f64::from(children) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / f64::from(people));
}

// === accept: the suggestion with into
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = (adults + children).into();
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: both counts as u8
fn main() {
    let adults: u8 = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: both counts as usize
fn main() {
    let adults: usize = 2;
    let children: usize = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: smaller decimal numbers
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price: f32 = 12.5;
    let child_price: f32 = 6.25;

    let people = adults + children;
    let total = adults as f32 * adult_price + children as f32 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f32);
}

// === accept: two decimals asked for
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total:.2}");
    println!("That is {:.2} each", total / people as f64);
}

// === accept: converted into new variables first
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let a = adults as f64;
    let c = children as f64;
    let people = a + c;
    let total = a * adult_price + c * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === accept: the old names used again for the new values
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let adults = adults as f64;
    let children = children as f64;
    let people = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === accept: a total that is added up
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let mut total = 0.0;
    total += adults as f64 * adult_price;
    total += children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: counting in cents
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 1250;
    let child_price = 625;

    let people = adults + children;
    let cents = adults * adult_price + children * child_price;
    let total = cents as f64 / 100.0;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: a variable for the share
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    let each = total / people as f64;
    println!("That is {each} each");
}

// === accept: everything on one println
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}\nThat is {} each", total / people as f64);
    
}

// === accept: the numbers written into the sum
fn main() {
    let adults = 2;
    let children = 3;

    let people = adults + children;
    let total = adults as f64 * 12.5 + children as f64 * 6.25;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: people counted as f64 only
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults as f64 + children as f64;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === accept: the counts stay integers and are cast with as where they meet a price
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: everything is a float, and 5.0 is still printed as 5
fn main() {
    let adults = 2.0;
    let children = 3.0;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: f64 = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === accept: single precision, with From instead of as
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5_f32;
    let child_price = 6.25;

    let people = adults + children;
    let total = f32::from(adults) * adult_price + f32::from(children) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / f32::from(people));
}

// === accept: whole cents, the decimals are put back when printing
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let cents = |price: f64| (price * 100.0).round() as u64;
    let money = |cents: u64| format!("{}.{:02}", cents / 100, cents % 100);

    let people = adults + u64::from(children);
    let total = adults * cents(adult_price) + u64::from(children) * cents(child_price);
    println!("{people} people pay {}", money(total));
    println!("That is {} each", money(total / people));
}

// === accept: a price type with its own Mul, Add, Div and Display
use std::fmt;
use std::ops::{Add, Div, Mul};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Euro(f64);

impl<N: Into<f64>> Mul<N> for Euro {
    type Output = Self;
    fn mul(self, count: N) -> Self {
        Self(self.0 * count.into())
    }
}

impl<N: Into<f64>> Div<N> for Euro {
    type Output = Self;
    fn div(self, count: N) -> Self {
        Self(self.0 / count.into())
    }
}

impl Add for Euro {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl fmt::Display for Euro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}", self.0)
    }
}

fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = Euro(12.5);
    let child_price = Euro(6.25);

    let people: i32 = adults + i32::from(children);
    let total = adult_price * adults + child_price * children;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === accept: one iterator item per person, chained and summed
use std::iter::{chain, repeat_n};

fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let tickets = chain(repeat_n(adult_price, adults), repeat_n(child_price, children.into()));
    let people = tickets.clone().count();
    let total: f64 = tickets.sum();
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: a fold over (count, price) pairs that keeps both sums at once
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let (people, total) = [(adults, adult_price), (children, child_price)]
        .into_iter()
        .fold((0_u8, 0.0), |(people, total), (count, price)| {
            (people + count, f64::from(count).mul_add(price, total))
        });
    println!("{people} people pay {total}\nThat is {each} each", each = total / f64::from(people));
}

// === accept: loops that add one ticket at a time, no multiplication
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let mut people: i32 = 0;
    let mut total = 0.0;
    let mut payers = 0.0;
    let mut waiting = children;
    for _ in 0..adults {
        people += 1;
        payers += 1.0;
        total += adult_price;
    }
    while waiting != 0 {
        waiting -= 1;
        people += 1;
        payers += 1.0;
        total += child_price;
    }
    println!("{people} people pay {total}");
    println!("That is {} each", total / payers);
}

// === accept: a Duration does the exact arithmetic with a decimal part and a whole divisor
use std::time::Duration;

fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = Duration::from_secs_f64(12.5);
    let child_price = Duration::from_secs_f64(6.25);

    let people: u32 = adults + u32::from(children);
    let total = adult_price * adults + child_price * children.into();
    println!("{people} people pay {}", total.as_secs_f64());
    println!("That is {} each", (total / people).as_secs_f64());
}

// === accept: checked narrowing to u8 with an error type and the ? operator
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = i32::checked_add(adults, children.into()).ok_or("too many people")?;
    let [adults, children, heads] = [adults, children.into(), people]
        .map(u8::try_from)
        .map(|n| n.map(f64::from));
    let total = adults? * adult_price + children? * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / heads?);
    Ok(())
}

// === accept: the conversion takes a detour through text
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let float = |n: &dyn ToString| n.to_string().parse::<f64>().expect("a number");

    let people: i32 = adults + children.to_string().parse::<i32>().unwrap();
    let total = float(&adults) * adult_price + float(&children) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / float(&people));
}

// === accept: all of it is computed by const functions at compile time
const ADULTS: i32 = 2;
const CHILDREN: u8 = 3;
const ADULT_PRICE: f64 = 12.5;
const CHILD_PRICE: f64 = 6.25;

const fn people() -> i32 {
    ADULTS + CHILDREN as i32
}

const fn total() -> f64 {
    ADULTS as f64 * ADULT_PRICE + CHILDREN as f64 * CHILD_PRICE
}

fn main() {
    println!("{} people pay {}", const { people() }, const { total() });
    println!("That is {} each", const { total() / people() as f64 });
}

// === accept: an extension trait and an enum, matched with if-let guards
trait Times {
    fn times(self, price: f64) -> f64;
}

impl<T: Into<f64>> Times for T {
    fn times(self, price: f64) -> f64 {
        self.into() * price
    }
}

#[derive(Clone, Copy)]
enum Group {
    Adults(i32),
    Children(u8),
}

impl Group {
    fn price(self) -> f64 {
        match self {
            Self::Adults(n) if let Ok(n) = u16::try_from(n) => n.times(12.5),
            Self::Adults(_) => 0.0,
            Self::Children(n) => n.times(6.25),
        }
    }

    fn heads(self) -> i32 {
        match self {
            Self::Adults(n) => n,
            Self::Children(n) => n.into(),
        }
    }
}

fn main() {
    let family = [Group::Adults(2), Group::Children(3)];
    let people = family.iter().map(|g| g.heads()).sum::<i32>();
    let total = family.map(Group::price).iter().sum::<f64>();
    println!("{people} people pay {total}");
    println!("That is {} each", total / f64::from(people));
}

// === accept: quarters of a euro as integers, a fraction that is reduced by hand
#[derive(Clone, Copy)]
struct Quarters {
    count: u32,
    shared_by: u32,
}

impl std::fmt::Display for Quarters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let whole = self.count / (4 * self.shared_by);
        let rest = self.count % (4 * self.shared_by) / self.shared_by;
        f.write_fmt(format_args!("{whole}{}", ["", ".25", ".5", ".75"][rest as usize]))
    }
}

fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let quarters = |price: f64| (price * 4.0) as u32;
    let people = adults + children as u32;
    let count = adults * quarters(adult_price) + children as u32 * quarters(child_price);
    println!("{people} people pay {}", Quarters { count, shared_by: 1 });
    println!("That is {} each", Quarters { count, shared_by: people });
}

// === accept: people keeps its type i32, shadowing gives a second people of type f64
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let children: i32 = children.into();
    let people: i32 = adults + children;
    let (adults, children): (f64, f64) = (adults.into(), children.into());
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    let people: f64 = people.into();
    println!("That is {} each", total / people);
}

// === accept: recursion, a width of 1, explicit decimals and a text that is built first
use std::fmt::Write as _;

fn pay(count: usize, price: f64) -> f64 {
    match count {
        0 => 0.0,
        n => price + pay(n - 1, price),
    }
}

fn main() {
    let mut text = String::new();
    let adults: usize = 2;
    let children = 3_u8;

    let people = adults + usize::from(children);
    let total = pay(adults, 12.5) + pay(children.into(), 6.25);
    writeln!(text, "{people:>1} people pay {total:.*}", 2).unwrap();
    writeln!(text, "That is {:0.2} each", total * (people as f64).recip()).unwrap();
    print!("{text}");
}

// === accept: every number is a f64 and there are no conversions
fn main() {
    let adults = 2.0;
    let children: f64 = 3.0;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: f64 = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === accept: f32 and not f64
fn main() {
    let adults: u8 = 2;
    let children: u8 = 3;
    let adult_price: f32 = 12.5;
    let child_price: f32 = 6.25;

    let people: i32 = (adults + children) as i32;
    let total: f32 = (adults as f32) * adult_price + (children as f32) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / (people as f32));
}

// === accept: f64::from and into, copied from the compiler messages
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + <u8 as Into<i32>>::into(children);
    let total = f64::from(adults) * adult_price + f64::from(children) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / Into::<f64>::into(people));
}

// === accept: extra variables with other names for the same numbers
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let children_i32 = children as i32;
    let adults_float: f64 = adults as f64;
    let children_float: f64 = children as f64;
    let people: i32 = adults + children_i32;
    let people_float = people as f64;

    let total_adults = adults_float * adult_price;
    let total_children = children_float * child_price;
    let total = total_adults + total_children;
    let each = total / people_float;
    println!("{people} people pay {total}");
    println!("That is {each} each");
}

// === accept: the same names again with let, each time with another type
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let children = i32::from(children);
    let people = adults + children;
    println!("{} people pay {}", people, {
        let adults = adults as f64;
        let children = children as f64;
        adults * adult_price + children * child_price
    });

    let people = people as f64;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("That is {} each", total / people);
}

// === accept: calculates in whole cents and puts the point back by hand
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    // floats are dangerous with money, I learned that in JS
    let adult_cents = (adult_price * 100.0) as i32;
    let child_cents = (child_price * 100.0) as i32;

    let people: i32 = adults + children as i32;
    let total = adults * adult_cents + children as i32 * child_cents;
    let each = total / people;
    println!("{people} people pay {}.{:02}", total / 100, total % 100);
    println!("That is {}.{:02} each", each / 100, each % 100);
}

// === accept: converts by way of strings, to_string and parse
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let children_number: i32 = children.to_string().parse().unwrap();
    let people: i32 = adults + children_number;
    let a: f64 = adults.to_string().parse::<f64>().unwrap();
    let c: f64 = format!("{}", children).parse::<f64>().unwrap();
    let total = a * adult_price + c * child_price;
    println!("{people} people pay {total}");
    let p: f64 = people.to_string().parse().expect("not a number");
    println!("That is {} each", total / p);
}

// === accept: rounds to two decimals in the format, like toFixed(2)
fn main() {
    let adults: i32 = 2;
    let children: i32 = 3;
    let adult_price: f64 = 12.5;
    let child_price: f64 = 6.25;

    let people: i32 = adults + children;
    let total: f64 = f64::from(adults) * adult_price + f64::from(children) * child_price;
    println!("{} people pay {:.2}", people, total);
    println!("That is {:.2} each", total / f64::from(people));
}

// === accept: buys the tickets one by one in two loops
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let mut people = 0;
    let mut total = 0.0;
    let mut people_f = 0.0;
    for _ in 0..adults {
        total += adult_price;
        people += 1;
        people_f += 1.0;
    }
    let mut i = 0;
    while i < children {
        total = total + child_price;
        people = people + 1;
        people_f = people_f + 1.0;
        i += 1;
    }
    println!("{people} people pay {total}");
    println!("That is {} each", total / people_f);
}

// === accept: a list with a price for every person, and sum
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let mut prices: Vec<f64> = vec![adult_price; adults];
    prices.extend(vec![child_price; children as usize]);
    let people = prices.len();
    let total: f64 = prices.iter().sum();
    println!("{people} people pay {total}");
    println!("That is {} each", total / prices.len() as f64);
}

// === accept: a struct Family with methods
struct Family {
    adults: i32,
    children: u8,
    adult_price: f64,
    child_price: f64,
}

impl Family {
    fn people(&self) -> i32 {
        return self.adults + self.children as i32;
    }

    fn total(&self) -> f64 {
        return self.adults as f64 * self.adult_price + self.children as f64 * self.child_price;
    }

    fn each(&self) -> f64 {
        self.total() / self.people() as f64
    }
}

fn main() {
    let family = Family { adults: 2, children: 3, adult_price: 12.5, child_price: 6.25 };
    println!("{} people pay {}", family.people(), family.total());
    println!("That is {} each", family.each());
}

// === accept: a helper function to_float and one println for both lines
fn to_float(n: i32) -> f64 {
    n as f64
}

fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + (children as i32);
    let total = to_float(adults) * adult_price + to_float(children.into()) * child_price;
    let each = total / to_float(people);
    println!("{people} people pay {total}\nThat is {each} each");
}

// === accept: everything becomes u8, with try_into and unwrap
fn main() {
    let adults = 2i64;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let adults: u8 = adults.try_into().unwrap();
    let people: u8 = adults + children;
    let total = (adults as f64) * adult_price + (children as f64) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / (people as f64));
}

// === accept: debug format for the prices and an array of tuples
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let groups: [(i32, f64); 2] = [(adults, adult_price), (children as i32, child_price)];
    let people = groups.iter().map(|g| g.0).sum::<i32>();
    let total = groups.iter().fold(0.0, |acc, (n, price)| acc + *n as f64 * price);
    println!("{:?} people pay {:?}", people, total);
    println!("That is {:?} each", total / people as f64);
}

// === accept: the price each is worked out first, and the total from that
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let extra = (adult_price - child_price) * adults as f64;
    let each = child_price + extra / people as f64;
    let total = each * people as f64;
    println!("{people} people pay {total}");
    println!("That is {each} each");
}

// === accept: every number is an f64, and 5.0 is printed as 5
fn main() {
    let adults = 2.0;
    let children = 3.0;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === accept: f32 and u16, converted with from and into
fn main() {
    let adults: u16 = 2;
    let children: u8 = 3;
    let adult_price: f32 = 12.5;
    let child_price: f32 = 6.25;

    let people: u16 = adults + u16::from(children);
    let children_total: f32 = f32::from(children) * child_price;
    let mut total: f32 = adults.into();
    total *= adult_price;
    total += children_total;
    println!("{people} people pay {total}");
    println!("That is {} each", total / f32::from(people));
}

// === accept: shadowing, two decimals in the format, and a check that contains 43.75
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let (adults, children) = (f64::from(adults), f64::from(children));
    let people = adults + children;
    let total: f64 = adults * adult_price + children * child_price;
    assert_eq!(total, 43.75); // 5 people pay 43.75
    println!("{people:.0} people pay {total:.2}");
    println!("That is {:.2} each", total / people);
}

// === accept: whole cents, made from the prices at the top
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let cents = |price: f64| (price * 100.0).round() as i32;
    let people: i32 = adults + i32::from(children);
    let total = adults * cents(adult_price) + i32::from(children) * cents(child_price);
    let each = total / people;
    println!("{people} people pay {}.{:02}", total / 100, total % 100);
    println!("That is {}.{:02} each", each / 100, each % 100);
}

// === accept: a price is added for each person in a loop, nothing is multiplied
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let mut people = 0;
    let mut total = 0.0;
    for _ in 0..adults {
        people += 1;
        total += adult_price;
    }
    for _ in 0..children {
        people += 1;
        total += child_price;
    }
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: a list of all prices with sum and len
use std::iter::repeat_n;

fn main() {
    let adults: usize = 2;
    let children: usize = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let prices: Vec<f64> = repeat_n(adult_price, adults)
        .chain(repeat_n(child_price, children))
        .collect();
    let total: f64 = prices.iter().sum();
    println!("{} people pay {}", prices.len(), total);
    println!("That is {} each", total / prices.len() as f64);
}

// === accept: Duration does the sums, a second stands for a euro
use std::time::Duration;

fn main() {
    let adults: u32 = 2;
    let children: u8 = 3;
    let adult_price = Duration::from_secs_f64(12.5);
    let child_price = Duration::from_secs_f64(6.25);

    let people = adults + u32::from(children);
    let total = adult_price * adults + child_price * children.into();
    println!("{people} people pay {}", total.as_secs_f64());
    println!("That is {} each", (total / people).as_secs_f64());
}

// === accept: own types with Add, Mul and Display
use std::fmt;
use std::ops::{Add, Div, Mul};

#[derive(Clone, Copy)]
struct Money(f64);

impl Mul<Money> for u8 {
    type Output = Money;
    fn mul(self, price: Money) -> Money {
        Money(self as f64 * price.0)
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Div<u8> for Money {
    type Output = Money;
    fn div(self, parts: u8) -> Money {
        Money(self.0 / parts as f64)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = Money(12.5);
    let child_price = Money(6.25);

    let people = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === accept: constants above main, and one println for both lines
const ADULTS: i32 = 2;
const CHILDREN: u8 = 3;
const ADULT_PRICE: f64 = 12.5;
const CHILD_PRICE: f64 = 6.25;
const PEOPLE: i32 = ADULTS + CHILDREN as i32;
const TOTAL: f64 = ADULTS as f64 * ADULT_PRICE + CHILDREN as f64 * CHILD_PRICE;

fn main() {
    println!("{PEOPLE} people pay {TOTAL}\nThat is {0} each", TOTAL / PEOPLE as f64);
}

// === accept: try_from with ?, and main gives back a Result
use std::error::Error;
use std::io::Write;

fn main() -> Result<(), Box<dyn Error>> {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: u8 = u8::try_from(adults)? + children;
    let total = f64::from(adults) * adult_price + f64::from(children) * child_price;
    let mut out = std::io::stdout();
    writeln!(out, "{people} people pay {total}")?;
    writeln!(out, "That is {} each", total / f64::from(people))?;
    Ok(())
}

// === accept: converted by printing to a text and reading it back
fn number(value: impl ToString) -> f64 {
    value.to_string().parse().expect("a number")
}

fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + number(children) as i32;
    let total = number(adults) * adult_price + number(children) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / number(people));
}

// === accept: a generic function, and debug format where it makes no difference
fn cost<N: Into<f64>>(count: N, price: f64) -> f64 {
    count.into() * price
}

fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + i32::from(children);
    let total = cost(adults, adult_price) + cost(children, child_price);
    println!("{people:?} people pay {total:?}");
    println!("That is {:?} each", cost(1, total) / f64::from(people));
}

// === accept: quarters of a euro in whole numbers, turned into f64 at the end
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let quarters = adults * (adult_price * 4.0) as i32 + children as i32 * (child_price * 4.0) as i32;
    println!("{people} people pay {}", quarters as f64 / 4.0);
    println!("That is {} each", quarters as f64 / (4 * people) as f64);
}

// === accept: a struct with methods, and tests that are not part of the program
struct Family {
    adults: u64,
    children: u64,
}

impl Family {
    fn people(&self) -> u64 {
        self.adults + self.children
    }

    fn total(&self, adult_price: f64, child_price: f64) -> f64 {
        (self.adults as f64).mul_add(adult_price, self.children as f64 * child_price)
    }
}

fn main() {
    let family = Family { adults: 2, children: 3 };
    let total = family.total(12.5, 6.25);
    println!("{} people pay {total}", family.people());
    println!("That is {} each", total / family.people() as f64);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_pays_nothing() {
        assert_eq!(Family { adults: 0, children: 0 }.total(1.0, 1.0), 0.0);
    }
}

// === accept: the price for each is the mean of the two groups, the total comes from it
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let share = |group: i32| group as f64 / people as f64;
    let each = share(adults) * adult_price + share(children.into()) * child_price;
    println!("{people} people pay {}", each * people as f64);
    println!("That is {each} each");
}

// === accept: an earlier solution, keep u8
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: one decimal only
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total:.1}");
    println!("That is {} each", total / people as f64);
}

// === reject: decimal places that nobody asked for
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {:.3} each", total / people as f64);
}

// === reject: whole numbers for the total
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = (adults as f64 * adult_price + children as f64 * child_price) as i32;
    println!("{people} people pay {total}");
    println!("That is {} each", total as f64 / people as f64);
}

// === reject: divided by the adults
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / adults as f64);
}

// === reject: both pay the adult price
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = people as f64 * adult_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: the prices swapped
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * child_price + children as f64 * adult_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: only the first product converted
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: the last division forgotten
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: the sum still a mix of types
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: the shared price is rounded
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", (total / people as f64).round());
}

// === reject: debug printing of an f64 count
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults as f64 + children as f64;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people:?} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: only the first line is printed
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    
}

// === reject: multiplied as text
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = "43.75";
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: only the sum of the people is repaired
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: the last division still mixes a float and an integer
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + i32::from(children);
    let total = f64::from(adults) * adult_price + f64::from(children) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: there is no lossless From from i32 to f32
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5_f32;
    let child_price = 6.25_f32;

    let people: i32 = adults + i32::from(children);
    let total = f32::from(adults) * adult_price + f32::from(children) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / f32::from(people));
}

// === reject: the prices are cut down to whole numbers
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults * adult_price as i32 + children as i32 * child_price as i32;
    println!("{people} people pay {total}");
    println!("That is {} each", total as f64 / people as f64);
}

// === reject: the first line is right, but the division is done with integers
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total as i32 / people);
}

// === reject: floats everywhere and debug format, so there are 5.0 people
fn main() {
    let adults = 2.0;
    let children = 3.0;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: f64 = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people:?} people pay {total:?}");
    println!("That is {:?} each", total / people);
}

// === reject: the two prices are swapped
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * child_price + children as f64 * adult_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: the sum is written out in the last line without brackets
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let adults = f64::from(adults);
    let children = f64::from(children);
    let people = adults + children;
    println!("{people} people pay {}", adults * adult_price + children * child_price);
    println!("That is {} each", adults * adult_price + children * child_price / people);
}

// === reject: rounded to one decimal
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total:.1}");
    println!("That is {:.1} each", total / people as f64);
}

// === reject: the total is shared by the adults only
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / adults as f64);
}

// === reject: whole cents that are never turned back into euros
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults * (adult_price * 100.0) as i32 + children as i32 * (child_price * 100.0) as i32;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: cents in a u8, where as stops at 255
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let adult_cents = (adult_price * 100.0) as u8;
    let child_cents = (child_price * 100.0) as u8;
    let people: i32 = adults + i32::from(children);
    let total = f64::from(adults) * f64::from(adult_cents) + f64::from(children) * f64::from(child_cents);
    println!("{people} people pay {}", total / 100.0);
    println!("That is {} each", total / 100.0 / f64::from(people));
}

// === reject: from_bits reads the bits of the count instead of converting the number
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: u64 = adults + u64::from(children);
    let total = f64::from_bits(adults) * adult_price + f64::from_bits(children.into()) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: a currency sign that is not in the asked output
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay €{total}");
    println!("That is €{} each", total / people as f64);
}

// === reject: the numbers are padded with a width, which leaves extra spaces
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total:6.2}");
    println!("That is {:6.2} each", total / people as f64);
}

// === reject: converts the comparison with 0 instead of the count, so every group counts as one ticket
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = f64::from(adults > 0) * adult_price + f64::from(children > 0) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: the division at the end is not repaired
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: float(...) as in Python
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = float(adults) * adult_price + float(children) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: people is a f64 now, but still gets an i32
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: f64 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: the prices are cut off to whole numbers
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults * adult_price as i32 + children as i32 * child_price as i32;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: only the total that is printed is a whole number
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    let total_to_pay = total as i32;
    println!("{people} people pay {total_to_pay}");
    println!("That is {} each", total / people as f64);
}

// === reject: one decimal and not two
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {:.1}", total);
    println!("That is {:.1} each", total / people as f64);
}

// === reject: people is a float in debug format, so it prints 5.0
fn main() {
    let adults = 2.0;
    let children = 3.0;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: f64 = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{:?} people pay {:?}", people, total);
    println!("That is {:?} each", total / people);
}

// === reject: no brackets, so it divides by the adults and then adds the children
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / adults as f64 + children as f64);
}

// === reject: the two prices are swapped (2)
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = f64::from(adults) * child_price + f64::from(children) * adult_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / f64::from(people));
}

// === reject: glues 2 and 3 together to 23 people
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = format!("{}{}", adults, children).parse().unwrap();
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: compiles, but panics, because 43.75 is no i32
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    let total_number: i32 = total.to_string().parse().unwrap();
    println!("That is {} each", total_number / people);
}

// === reject: calculates in cents and forgets to go back
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let adult_cents = (adult_price * 100.0) as i32;
    let child_cents = (child_price * 100.0) as i32;
    let people: i32 = adults + children as i32;
    let total = adults * adult_cents + children as i32 * child_cents;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: the cents are squeezed into a u8, which stops at 255
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: u8 = adults as u8 + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    let cents = (total * 100.0) as u8;
    println!("{people} people pay {}", cents as f64 / 100.0);
    println!("That is {} each", total / people as f64);
}

// === reject: a print of the converted number is left behind
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let children_i32 = children as i32;
    println!("{children_i32}");
    let people: i32 = adults + children_i32;
    let total = adults as f64 * adult_price + children_i32 as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: the word each has fallen off the second line
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    let each = total / people as f64;
    println!("{people} people pay {total}");
    println!("That is {each}");
}

// === reject: the starting code, not changed
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: three decimals, 43.750 and 8.750
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total:.3}");
    println!("That is {:.3} each", total / people as f64);
}

// === reject: the last line is a mean of the two prices, 9.375
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", (adult_price + child_price) / 2.0);
}

// === reject: a share in f32, so 8.75 comes out with a very small mistake
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    let share = 1.0 / people as f32;
    println!("{people} people pay {total}");
    println!("That is {} each", total * share as f64);
}

// === reject: a comma instead of a point
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {}", total.to_string().replace('.', ","));
    println!("That is {} each", (total / people as f64).to_string().replace('.', ","));
}

// === reject: one line more, with the count of the adults
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    println!("{adults} adults and {children} children");
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: a full stop at the end of the last line
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each.", total / people as f64);
}

// === reject: a width of 6 puts an extra space before 43.75
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total:6.2}");
    println!("That is {:.2} each", total / people as f64);
}

// === reject: the adults are left out of people, 3 people and 14.58
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: checked_div gives an Option, so Some(875) is in the text
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {:?} each", ((total * 100.0) as i32).checked_div(people));
}

// === reject: the cents are kept in a u8, which is too small for them
fn main() {
    let adults: u8 = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let cents = adults * (adult_price * 100.0) as u8 + children * (child_price * 100.0) as u8;
    println!("{people} people pay {}", cents as f64 / 100.0);
    println!("That is {} each", cents as f64 / 100.0 / people as f64);
}
