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
