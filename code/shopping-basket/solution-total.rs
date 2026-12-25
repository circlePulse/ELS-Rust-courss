pub struct Basket {
    names: Vec<String>,
    total: u32,
}

impl Basket {
    pub fn new() -> Self {
        Self { names: Vec::new(), total: 0 }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.names.push(name.to_string());
        self.total += price;
    }

    pub fn total(&self) -> u32 {
        self.total
    }

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.names {
            if item == name {
                return true;
            }
        }
        false
    }
}
