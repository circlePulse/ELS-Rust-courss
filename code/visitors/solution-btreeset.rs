use std::collections::BTreeSet;

pub struct Visitors {
    names: BTreeSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: BTreeSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_string())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.push(name.clone());
        }
        list
    }
}
