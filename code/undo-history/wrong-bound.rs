pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T: PartialEq> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}
