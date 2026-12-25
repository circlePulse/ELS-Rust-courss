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

    pub fn contains(&self, name: &str) -> bool {
        for (other, _) in &self.items {
            if other == name {
                return true;
            }
        }
        false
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

    pub fn contains(&self, name: &str) -> bool {
        for i in 0..self.names.len() {
            if self.names[i] == name {
                return true;
            }
        }
        false
    }
}

// === accept: the total in a field, and only the names
pub struct Basket {
    names: Vec<String>,
    total: u32,
}

impl Basket {
    pub fn new() -> Self {
        Self { names: vec![], total: 0 }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.names.push(name.to_string());
        self.total += price;
    }

    pub fn total(&self) -> u32 {
        self.total
    }

    pub fn contains(&self, name: &str) -> bool {
        self.names.contains(&name.to_string())
    }
}

// === accept: an Item with its own new
pub struct Item {
    name: String,
    price: u32,
}

impl Item {
    fn new(name: &str, price: u32) -> Self {
        Self { name: name.to_string(), price }
    }

    fn is_called(&self, name: &str) -> bool {
        self.name == name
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
        let item = Item::new(name, price);
        self.items.push(item);
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.is_called(name) {
                return true;
            }
        }
        false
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}

// === accept: a variable for the answer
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

    pub fn contains(&self, name: &str) -> bool {
        let mut found = false;
        for item in &self.items {
            if item.name == name {
                found = true;
            }
        }
        found
    }
}

// === accept: a while loop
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

    pub fn contains(&self, name: &str) -> bool {
        let mut i = 0;
        while i < self.items.len() && self.items[i].name != name {
            i += 1;
        }
        i < self.items.len()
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

    pub fn contains(&self, name: &str) -> bool {
        self.items.iter().any(|item| item.name == name)
    }
}

// === accept: everything pub
pub struct Item {
    pub name: String,
    pub price: u32,
}

pub struct Basket {
    pub items: Vec<Item>,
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}

// === accept: derives Default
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}

// === accept: new items at the front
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}

// === reject: skips an item that was the last one too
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
        if let Some(last) = self.items.last() {
            if last.name == name {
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}

// === reject: the price replaces the old one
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
                item.price = price;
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}

// === reject: ignores free items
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}

// === reject: all names in one string
pub struct Basket {
    names: String,
    total: u32,
}

impl Basket {
    pub fn new() -> Self {
        Self { names: String::new(), total: 0 }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.names.push_str(&format!("{name}\n"));
        self.total += price;
    }

    pub fn total(&self) -> u32 {
        self.total
    }

    pub fn contains(&self, name: &str) -> bool {
        for line in self.names.split('\n') {
            if line == name {
                return true;
            }
        }
        false
    }
}

// === reject: looks at the first item only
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

    pub fn contains(&self, name: &str) -> bool {
        if self.items.is_empty() {
            return false;
        }
        self.items[0].name == name
    }
}

// === reject: looks at the last item only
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

    pub fn contains(&self, name: &str) -> bool {
        let mut found = false;
        for item in &self.items {
            found = item.name == name;
        }
        found
    }
}

// === reject: a part of the name is enough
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name.contains(name) {
                return true;
            }
        }
        false
    }
}

// === reject: the start of the name is enough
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name.starts_with(name) {
                return true;
            }
        }
        false
    }
}

// === reject: ignores upper and lower case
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name.to_lowercase() == name.to_lowercase() {
                return true;
            }
        }
        false
    }
}

// === reject: ignores spaces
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name.trim() == name.trim() {
                return true;
            }
        }
        false
    }
}

// === reject: the opposite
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

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return false;
            }
        }
        true
    }
}

// === reject: total empties the basket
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

    pub fn total(&mut self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        self.items.clear();
        sum
    }

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}
