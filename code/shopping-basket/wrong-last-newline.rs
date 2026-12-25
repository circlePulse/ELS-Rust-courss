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
