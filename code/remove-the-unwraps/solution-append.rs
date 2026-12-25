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
