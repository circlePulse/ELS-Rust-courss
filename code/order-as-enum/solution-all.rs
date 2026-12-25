#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        match self {
            Order::Open => Order::Paid,
            Order::Paid => Order::Paid,
            Order::Shipped { tracking } => Order::Shipped { tracking },
            Order::Cancelled => Order::Cancelled,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Open => Order::Open,
            Order::Paid => Order::Shipped { tracking },
            Order::Shipped { tracking } => Order::Shipped { tracking },
            Order::Cancelled => Order::Cancelled,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            Order::Shipped { tracking } => Order::Shipped { tracking },
            Order::Cancelled => Order::Cancelled,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { tracking } => format!("shipped, number {tracking}"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}
