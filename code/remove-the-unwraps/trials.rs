// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: if let for both
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        if let Some(product) = self.find(name) {
            let mut text = format!("{name}: {}", product.final_price());
            if let Some(note) = &product.note {
                text.push_str(&format!(" ({note})"));
            }
            return text;
        }
        format!("{name}: not in stock")
    }
}

// === accept: match for the discount
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        match self.discount {
            Some(discount) => self.price - discount,
            None => self.price,
        }
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                if let Some(note) = &product.note {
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
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        if let Some(discount) = self.discount {
            self.price - discount
        } else {
            self.price
        }
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                if let Some(note) = &product.note {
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
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            None => format!("{name}: not in stock"),
            Some(product) => match &product.note {
                Some(note) => format!("{name}: {} ({note})", product.final_price()),
                None => format!("{name}: {}", product.final_price()),
            },
        }
    }
}

// === accept: the name of the product
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                if let Some(note) = &product.note {
                    format!("{}: {price} ({note})", product.name)
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === accept: a clone of the note
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                if let Some(note) = product.note.clone() {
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
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let Some(product) = self.find(name) else {
            return format!("{name}: not in stock");
        };
        let price = product.final_price();
        match &product.note {
            Some(note) => format!("{name}: {price} ({note})"),
            None => format!("{name}: {price}"),
        }
    }
}

// === accept: is_none first, then unwrap
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let found = self.find(name);
        if found.is_none() {
            return format!("{name}: not in stock");
        }
        let product = found.unwrap();
        let price = product.final_price();
        if product.note.is_none() {
            return format!("{name}: {price}");
        }
        let note = product.note.clone().unwrap();
        format!("{name}: {price} ({note})")
    }
}

// === accept: map
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        self.find(name).map(|product| {
            let note = product.note.as_ref().map(|note| format!(" ({note})")).unwrap_or_default();
            format!("{name}: {}{note}", product.final_price())
        }).unwrap_or(format!("{name}: not in stock"))
    }
}

// === accept: a pattern for the fields
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(Product { note: Some(note), price, discount, .. }) => {
                format!("{name}: {} ({note})", price - discount.unwrap_or(0))
            }
            Some(product) => format!("{name}: {}", product.final_price()),
            None => format!("{name}: not in stock"),
        }
    }
}

// === accept: ref in the pattern
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                if let Some(ref note) = product.note {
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
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap()
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let product = self.find(name).unwrap();
        let note = product.note.clone().unwrap();
        format!("{name}: {} ({note})", product.final_price())
    }
}

// === reject: a price of 0 is not in stock
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) if product.final_price() > 0 => {
                let price = product.final_price();
                match &product.note {
                    Some(note) => format!("{name}: {price} ({note})"),
                    None => format!("{name}: {price}"),
                }
            }
            _ => format!("{name}: not in stock"),
        }
    }
}

// === reject: only the discount
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let product = self.find(name).unwrap();
        let note = product.note.clone().unwrap();
        format!("{name}: {} ({note})", product.final_price())
    }
}

// === reject: a wrong default
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(1)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                if let Some(note) = &product.note {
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
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(self.price)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                if let Some(note) = &product.note {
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
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                if let Some(note) = &product.note {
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
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let note = product.note.clone().unwrap_or(String::new());
                format!("{name}: {} ({note})", product.final_price())
            }
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: no note at all
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => format!("{name}: {}", product.final_price()),
            None => format!("{name}: not in stock"),
        }
    }
}

// === reject: an empty note counts as none
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                let note = product.note.clone().unwrap_or(String::new());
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

// === reject: an empty string for a missing product
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                if let Some(note) = &product.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => String::new(),
        }
    }
}

// === reject: no name for a missing product
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.final_price();
                if let Some(note) = &product.note {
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
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(product) => {
                let price = product.price;
                if let Some(note) = &product.note {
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
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&mut self, name: &str) -> String {
        let mut index = self.products.len();
        for i in 0..self.products.len() {
            if self.products[i].name == name {
                index = i;
            }
        }
        match self.products.get_mut(index) {
            Some(product) => {
                let price = product.final_price();
                if let Some(note) = product.note.take() {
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
pub struct Product {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub products: Vec<Product>,
}

impl Product {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Product> {
        for product in &self.products {
            if product.name == name {
                return Some(product);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let product = self.find(name).expect("the product should be in the shop");
        format!("{name}: {}", product.final_price())
    }
}
