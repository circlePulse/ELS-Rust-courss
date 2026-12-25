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
