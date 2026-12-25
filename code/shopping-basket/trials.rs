// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: tuples instead of a second struct
pub struct Basket {
    items: Vec<(String, u32)>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push((name.to_string(), price));
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.1;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for (name, price) in &self.items {
            text.push_str(&format!("{name}: {price}\n"));
        }
        format!("{text}total: {}", self.total())
    }
}

// === accept: two lists
pub struct Basket {
    names: Vec<String>,
    prices: Vec<u32>,
}

impl Basket {
    pub fn new() -> Basket {
        Basket { names: Vec::new(), prices: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.names.push(String::from(name));
        self.prices.push(price);
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for price in &self.prices {
            sum += price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for i in 0..self.names.len() {
            text = format!("{text}{}: {}\n", self.names[i], self.prices[i]);
        }
        text + &format!("total: {}", self.total())
    }
}

// === accept: keeps the total in a field
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
    total: u32,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: vec![], total: 0 }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
        self.total += price;
    }

    pub fn total(&self) -> u32 {
        self.total
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&item.name);
            text.push_str(": ");
            text.push_str(&item.price.to_string());
            text.push('\n');
        }
        text.push_str(&format!("total: {}", self.total));
        text
    }
}

// === accept: keeps the receipt in a field
pub struct Basket {
    lines: String,
    total: u32,
}

impl Basket {
    pub fn new() -> Self {
        Self { lines: String::new(), total: 0 }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.lines.push_str(&format!("{name}: {price}\n"));
        self.total += price;
    }

    pub fn total(&self) -> u32 {
        self.total
    }

    pub fn receipt(&self) -> String {
        format!("{}total: {}", self.lines, self.total)
    }
}

// === accept: an Item with its own new and line
pub struct Item {
    name: String,
    price: u32,
}

impl Item {
    fn new(name: &str, price: u32) -> Self {
        Self { name: name.to_string(), price }
    }

    fn line(&self) -> String {
        format!("{}: {}", self.name, self.price)
    }
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item::new(name, price));
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&item.line());
            text.push_str("\n");
        }
        text.push_str("total: ");
        text.push_str(&self.total().to_string());
        text
    }
}

// === accept: loops over the indexes
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for i in 0..self.items.len() {
            sum += self.items[i].price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === accept: iterators
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        self.items.iter().map(|item| item.price).sum()
    }

    pub fn receipt(&self) -> String {
        let mut lines: Vec<String> = self.items.iter().map(|item| format!("{}: {}", item.name, item.price)).collect();
        lines.push(format!("total: {}", self.total()));
        lines.join("\n")
    }
}

// === accept: everything pub
pub struct Item {
    pub name: String,
    pub price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === accept: prices in a u64
struct Item {
    name: String,
    price: u64,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price: price as u64 });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum as u32
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === accept: derives Default
#[derive(Default)]
struct Item {
    name: String,
    price: u32,
}

#[derive(Default)]
pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === accept: a separate function for a line
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&line(&item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

fn line(name: &str, price: u32) -> String {
    format!("{name}: {price}\n")
}

// === reject: total of the last item only
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum = item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: counts the items
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += 1;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: starts with something
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: vec![Item { name: String::from("tea"), price: 350 }] }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: replaces the last item
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.clear();
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: new items go to the front
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.insert(0, Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: a newline at the end
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}\n", self.total()));
        text
    }
}

// === reject: no space after the colon
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}:{}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: no newline between the items
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: the total comes first
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = format!("total: {}\n", self.total());
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text
    }
}

// === reject: nothing for an empty basket
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        if self.items.is_empty() {
            return String::new();
        }
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: each item once
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        for item in &self.items {
            if item.name == name {
                return;
            }
        }
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: adds up the prices of the same item
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        for item in &mut self.items {
            if item.name == name {
                item.price += price;
                return;
            }
        }
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: receipt empties the basket
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&mut self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        self.items.clear();
        text
    }
}

// === reject: prices in a u16
struct Item {
    name: String,
    price: u16,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price: price as u16 });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price as u32;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}

// === reject: skips items without a price
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        if price == 0 {
            return;
        }
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn receipt(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{}: {}\n", item.name.trim(), item.price));
        }
        text.push_str(&format!("total: {}", self.total()));
        text
    }
}
