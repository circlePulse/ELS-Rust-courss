use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth);
        self.berths.get(name).copied()
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}
