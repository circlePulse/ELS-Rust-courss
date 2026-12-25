pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(size) => size * 4,
            Ticket::Season { days, .. } => (days * 2).min(100),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Ticket::Single => String::from("Single"),
            Ticket::Group(size) => format!("Group of {size}"),
            Ticket::Season { owner, days } => format!("{owner}, {days} days"),
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Ticket::Season { days, .. } => *days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}
