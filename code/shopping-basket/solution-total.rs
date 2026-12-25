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
        Self { items: Vec::new(), total: 0 }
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
            text.push_str(&format!("{}: {}\n", item.name, item.price));
        }
        text.push_str(&format!("total: {}", self.total));
        text
    }
}
