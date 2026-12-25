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
