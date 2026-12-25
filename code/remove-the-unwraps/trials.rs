// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: if let for both
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        if let Some(item) = self.find(name) {
            let mut text = format!("{name}: {}", item.final_price());
            if let Some(note) = &item.note {
                text.push_str(&format!(" ({note})"));
            }
            return text;
        }
        format!("{name}: not in stock")
    }
}

// === accept: match for the discount
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        match self.discount {
            Some(discount) => self.price - discount,
            None => self.price,
        }
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = &item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === accept: if let for the discount
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        if let Some(discount) = self.discount {
            self.price - discount
        } else {
            self.price
        }
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = &item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === accept: two matches
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            None => format!("{name}: not in stock"),
            Some(item) => match &item.note {
                Some(note) => format!("{name}: {} ({note})", item.final_price()),
                None => format!("{name}: {}", item.final_price()),
            },
        }
    }
}

// === accept: the name of the item
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = &item.note {
                    format!("{}: {price} ({note})", item.name)
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === accept: a clone of the note
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = item.note.clone() {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === accept: let else
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let Some(item) = self.find(name) else {
            return format!("{name}: not in stock");
        };
        let price = item.final_price();
        match &item.note {
            Some(note) => format!("{name}: {price} ({note})"),
            None => format!("{name}: {price}"),
        }
    }
}

// === accept: is_none first, then unwrap
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let found = self.find(name);
        if found.is_none() {
            return format!("{name}: not in stock");
        }
        let item = found.unwrap();
        let price = item.final_price();
        if item.note.is_none() {
            return format!("{name}: {price}");
        }
        let note = item.note.clone().unwrap();
        format!("{name}: {price} ({note})")
    }
}

// === accept: map
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        self.find(name).map(|item| {
            let note = item.note.as_ref().map(|note| format!(" ({note})")).unwrap_or_default();
            format!("{name}: {}{note}", item.final_price())
        }).unwrap_or(format!("{name}: not in stock"))
    }
}

// === accept: a pattern for the fields
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(Item { note: Some(note), price, discount, .. }) => {
                format!("{name}: {} ({note})", price - discount.unwrap_or(0))
            }
            Some(item) => format!("{name}: {}", item.final_price()),
            None => format!("{name}: not in stock"),
        }
    }
}

// === accept: ref in the pattern
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(ref note) = item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: the original code
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap()
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let item = self.find(name).unwrap();
        let price = item.final_price();
        let note = item.note.clone().unwrap();
        format!("{name}: {price} ({note})")
    }
}

// === reject: a price of 0 is not in stock
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) if item.final_price() > 0 => {
                let price = item.final_price();
                match &item.note {
                    Some(note) => format!("{name}: {price} ({note})"),
                    None => format!("{name}: {price}"),
                }
            }
            _ => format!("{name}: not in stock"),
        }
    }
}

// === reject: only the discount
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let item = self.find(name).unwrap();
        let price = item.final_price();
        let note = item.note.clone().unwrap();
        format!("{name}: {price} ({note})")
    }
}

// === reject: a wrong default
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(1)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = &item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: free without a discount
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(self.price)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = &item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: ignores the discount
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = &item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: empty brackets without a note
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let note = item.note.clone().unwrap_or(String::new());
                format!("{name}: {} ({note})", item.final_price())
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: no note at all
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => format!("{name}: {}", item.final_price()),
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: an empty note counts as none
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                let note = item.note.clone().unwrap_or(String::new());
                if note.is_empty() {
                    format!("{name}: {price}")
                } else {
                    format!("{name}: {price} ({note})")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: an empty string for a missing item
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = &item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => String::new(),
        }
    }
}

// === reject: no name for a missing item
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = &item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => String::from("not in stock"),
        }
    }
}

// === reject: the full price
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.price;
                if let Some(note) = &item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: takes the note away
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&mut self, name: &str) -> String {
        let mut index = self.items.len();
        for i in 0..self.items.len() {
            if self.items[i].name == name {
                index = i;
            }
        }
        match self.items.get_mut(index) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = item.note.take() {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: expect
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let item = self.find(name).expect("the item should be in the shop");
        format!("{name}: {}", item.final_price())
    }
}
