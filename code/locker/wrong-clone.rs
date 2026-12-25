pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.clone()
    }
}
