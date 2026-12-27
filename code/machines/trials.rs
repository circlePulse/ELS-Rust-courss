// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: checked_sub
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        let after = self.left.checked_sub(1)?;
        self.left = after;
        Some(after + 1)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === accept: if and else
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next <= self.last {
            self.next += 1;
            Some(format!("ticket {}", self.next - 1))
        } else {
            None
        }
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === accept: Self::Product in the impl
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<Self::Product> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<Self::Product> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === accept: impl Machine and where
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M>(machine: &mut M) -> Vec<<M as Machine>::Product>
where
    M: Machine,
{
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === accept: a loop with a match
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    loop {
        match machine.next_product() {
            Some(product) => products.push(product),
            None => return products,
        }
    }
}

// === accept: a loop with let else
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    loop {
        let Some(product) = machine.next_product() else {
            break;
        };
        products.push(product);
    }
    products
}

// === accept: a default method
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;

    fn rest(&mut self) -> Vec<Self::Product> {
        let mut products = Vec::new();
        while let Some(product) = self.next_product() {
            products.push(product);
        }
        products
    }
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    machine.rest()
}

// === accept: from_fn
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    std::iter::from_fn(|| machine.next_product()).collect()
}

// === accept: a match on the number
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        match self.left {
            0 => None,
            n => {
                self.left = n - 1;
                Some(n)
            }
        }
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === accept: also without a fixed size
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine + ?Sized>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === accept: derives on the types
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: the countdown ends with 0
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        Some(self.left)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: the countdown never changes
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: the countdown stops at 1
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left <= 1 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: the last ticket is missing
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next >= self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: tickets without an end
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: only the number of the ticket
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("{}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: the first ticket is skipped
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        self.next += 1;
        let ticket = format!("ticket {}", self.next);
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: the tickets start again
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            self.next = 1;
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: the first product is lost
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    machine.next_product();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: only one product
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    if let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: all_products needs Clone
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M>(machine: &mut M) -> Vec<M::Product>
where
    M: Machine,
    M::Product: Clone,
{
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: all_products from the last to the first
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.insert(0, product);
    }
    products
}

// === reject: a type parameter instead of an associated type
pub trait Machine<P> {
    fn next_product(&mut self) -> Option<P>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine<u32> for Countdown {
    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        Some(self.left + 1)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine<String> for Tickets {
    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        self.next += 1;
        Some(format!("ticket {}", self.next - 1))
    }
}

pub fn all_products<P, M: Machine<P>>(machine: &mut M) -> Vec<P> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}

// === reject: asks once more after the end
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    machine.next_product();
    products
}

// === reject: compares only with ==
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next == self.last + 1 {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}
