pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.push(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.names.clone();
        list.sort();
        list
    }
}
