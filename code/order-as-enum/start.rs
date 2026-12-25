#[derive(Debug, PartialEq)]
pub struct Order {
    pub paid: bool,
    pub shipped: bool,
    pub cancelled: bool,
    pub tracking: String,
}

impl Order {
    pub fn pay(mut self) -> Order {
        self.paid = true;
        self
    }

    pub fn ship(mut self, tracking: String) -> Order {
        self.shipped = true;
        self.tracking = tracking;
        self
    }

    pub fn cancel(mut self) -> Order {
        self.cancelled = true;
        self
    }

    pub fn status(&self) -> String {
        if self.cancelled {
            String::from("cancelled")
        } else if self.shipped {
            format!("shipped, number {}", self.tracking)
        } else if self.paid {
            String::from("paid")
        } else {
            String::from("open")
        }
    }
}
