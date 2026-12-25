// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: star in front of each
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(size) => *size * 4,
            Ticket::Season { days, .. } => (*days * 2).min(100),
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

// === accept: if for the largest price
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
            Ticket::Season { days, .. } => {
                if *days > 50 {
                    100
                } else {
                    days * 2
                }
            }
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

// === accept: days as a number of its own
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
            Ticket::Season { owner: _, days } => {
                let price = *days * 2;
                if price >= 100 { 100 } else { price }
            }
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

// === accept: the _ arm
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
            _ => {}
        }
    }
}

// === accept: () instead of braces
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
            Ticket::Single => (),
            Ticket::Group(_) => (),
        }
    }
}

// === accept: if let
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
        if let Ticket::Season { days, .. } = self {
            *days += more;
        }
    }
}

// === accept: Self
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Self::Single => 5,
            Self::Group(size) => size * 4,
            Self::Season { days, .. } => (days * 2).min(100),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::Single => String::from("Single"),
            Self::Group(size) => format!("Group of {size}"),
            Self::Season { owner, days } => format!("{owner}, {days} days"),
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Self::Season { days, .. } => *days += more,
            Self::Single | Self::Group(_) => {}
        }
    }
}

// === accept: a match with guards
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
            Ticket::Season { days, .. } if *days >= 50 => 100,
            Ticket::Season { days, .. } => days * 2,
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

// === accept: match on a dereferenced self
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match *self {
            Ticket::Single => 5,
            Ticket::Group(size) => size * 4,
            Ticket::Season { days, .. } => std::cmp::min(days * 2, 100),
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

// === accept: string methods for the label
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
            Ticket::Single => "Single".to_string(),
            Ticket::Group(size) => {
                let mut text = String::from("Group of ");
                text.push_str(&size.to_string());
                text
            }
            Ticket::Season { owner, days } => {
                let mut text = owner.clone();
                text.push_str(&format!(", {days} days"));
                text
            }
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Ticket::Season { days, .. } => *days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}

// === accept: replaces the whole ticket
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
            Ticket::Season { owner, days } => {
                *self = Ticket::Season { owner: owner.clone(), days: *days + more };
            }
            _ => {}
        }
    }
}

// === accept: derives traits
#[derive(Debug, Clone, PartialEq)]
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

// === reject: no largest price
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
            Ticket::Season { days, .. } => days * 2,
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

// === reject: at least 100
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
            Ticket::Season { days, .. } => (days * 2).max(100),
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

// === reject: no more than 100 days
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
            Ticket::Season { days, .. } => days.min(&100) * 2,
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

// === reject: the group pays as many singles
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(size) => size * 5,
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

// === reject: a group always costs the same
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(_) => 4,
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

// === reject: group prices have a limit too
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(size) => (size * 4).min(100),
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

// === reject: label without a space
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
            Ticket::Season { owner, days } => format!("{owner},{days} days"),
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Ticket::Season { days, .. } => *days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}

// === reject: label with a small letter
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
            Ticket::Single => String::from("single"),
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

// === reject: 1 day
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
            Ticket::Season { owner, days } => if *days == 1 { format!("{owner}, 1 day") } else { format!("{owner}, {days} days") },
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Ticket::Season { days, .. } => *days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}

// === reject: a debug string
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
            Ticket::Season { owner, days } => format!("{owner:?}, {days} days"),
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Ticket::Season { days, .. } => *days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}

// === reject: extend sets the days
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
            Ticket::Season { days, .. } => *days = more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}

// === reject: extend does nothing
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
            Ticket::Season { days, .. } => {
                let mut days = *days;
                days += more;
                let _ = days;
            }
            _ => {}
        }
    }
}

// === reject: extend makes the group larger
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
            Ticket::Group(size) => *size += more,
            Ticket::Single => {}
        }
    }
}

// === reject: extend turns a single into a season ticket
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
            Ticket::Group(_) => {}
            Ticket::Single => *self = Ticket::Season { owner: String::new(), days: more },
        }
    }
}

// === reject: label takes the ticket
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

    pub fn label(self) -> String {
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
