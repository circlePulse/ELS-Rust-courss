// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: every variant listed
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open => Order::Cancelled,
            Order::Paid => Order::Cancelled,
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

// === accept: _ and self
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
            _ => self,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            _ => self,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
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

// === accept: compares instead of matching
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        if self == Order::Open { Order::Paid } else { self }
    }

    pub fn ship(self, tracking: String) -> Order {
        if self == Order::Paid {
            return Order::Shipped { tracking };
        }
        self
    }

    pub fn cancel(self) -> Order {
        if self == Order::Open || self == Order::Paid {
            Order::Cancelled
        } else {
            self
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

// === accept: if let
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        if let Order::Open = self {
            Order::Paid
        } else {
            self
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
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

// === accept: Self
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Self {
        match self {
            Self::Open => Self::Paid,
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Self {
        match self {
            Self::Paid => Self::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Self {
        match self {
            Self::Open | Self::Paid => Self::Cancelled,
            other => other,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Self::Open => String::from("open"),
            Self::Paid => String::from("paid"),
            Self::Shipped { tracking } => format!("shipped, number {tracking}"),
            Self::Cancelled => String::from("cancelled"),
        }
    }
}

// === accept: arms in another order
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Shipped { .. } | Order::Cancelled => self,
            Order::Open | Order::Paid => Order::Cancelled,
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

// === accept: clones the number for the status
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { tracking } => String::from("shipped, number ") + tracking,
            Order::Cancelled => String::from("cancelled"),
        }
    }
}

// === accept: two if lets for the status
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
        }
    }

    pub fn status(&self) -> String {
        if let Order::Shipped { tracking } = self {
            return format!("shipped, number {}", tracking);
        }
        let text = match self {
            Order::Open => "open",
            Order::Paid => "paid",
            _ => "cancelled",
        };
        text.to_string()
    }
}

// === accept: one more trait
#[derive(Debug, Clone, PartialEq, Eq)]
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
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

// === accept: variants in another order
#[derive(Debug, PartialEq)]
pub enum Order {
    Cancelled,
    Shipped { tracking: String },
    Paid,
    Open,
}

impl Order {
    pub fn pay(self) -> Order {
        match self {
            Order::Open => Order::Paid,
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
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

// === accept: matches!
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        if matches!(self, Order::Open | Order::Paid) {
            return Order::Cancelled;
        }
        self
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

// === reject: the original struct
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

// === reject: everything can be paid
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        Order::Paid
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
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

// === reject: open orders are shipped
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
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

// === reject: ships everything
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        Order::Shipped { tracking }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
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

// === reject: a second number replaces the first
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid | Order::Shipped { .. } => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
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

// === reject: cancels everything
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        Order::Cancelled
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

// === reject: cancels only open orders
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open => Order::Cancelled,
            other => other,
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

// === reject: cancelled orders can be paid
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
            Order::Open | Order::Cancelled => Order::Paid,
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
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

// === reject: cancelled becomes open again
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            Order::Cancelled => Order::Open,
            other => other,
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

// === reject: the number is lost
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => {
                drop(tracking);
                Order::Shipped { tracking: String::new() }
            }
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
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

// === reject: status without the number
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { .. } => String::from("shipped"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}

// === reject: status with a capital letter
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("Open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { tracking } => format!("shipped, number {tracking}"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}

// === reject: status takes the order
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
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
        }
    }

    pub fn status(self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { tracking } => format!("shipped, number {tracking}"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}

// === reject: the number without a name
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped(String),
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        match self {
            Order::Open => Order::Paid,
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped(tracking),
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped(tracking) => format!("shipped, number {tracking}"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}
