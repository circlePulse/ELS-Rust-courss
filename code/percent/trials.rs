// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: panic! in an if
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        if value > 100 {
            panic!("a percentage can't be {value}");
        }
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === accept: match in new
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        match value {
            0..=100 => Percent { value },
            _ => panic!("too large: {value}"),
        }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === accept: Self
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Self {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Self { value })
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === accept: ok_or
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let number = text.strip_suffix('%').ok_or(format!("the % is missing: {text}"))?;
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === accept: ends_with and a slice
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        if !text.ends_with('%') {
            return Err(format!("the % is missing: {text}"));
        }
        let number = &text[..text.len() - 1];
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === accept: match with a range
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        match number.parse::<u32>() {
            Ok(value @ 0..=100) => Ok(Percent::new(value)),
            Ok(value) => Err(format!("more than 100: {value}")),
            Err(_) => Err(format!("not a number: {number}")),
        }
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === accept: stored as u8
pub struct Percent {
    value: u8,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value: value as u8 }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value as u32 / 100
    }
}

// === accept: u64 for the calculation
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        (amount as u64 * self.value as u64 / 100) as u32
    }
}

// === accept: a tuple struct
pub struct Percent(u32);

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent(value)
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.0 / 100
    }
}

// === accept: of takes self
#[derive(Clone, Copy)]
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === accept: map_err
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let value = number.parse::<u32>().map_err(|_| format!("not a number: {number}"))?;
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: new accepts everything
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: 100 is too much
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value < 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: new corrects the value
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        Percent { value: value.min(100) }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: a message without the number
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "too large");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: parse panics above 100
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: the sign is optional
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let number = text.strip_suffix('%').unwrap_or(text);
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: removes several signs
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        if !text.ends_with('%') {
            return Err(format!("the % is missing: {text}"));
        }
        let number = text.trim_end_matches('%');
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: cuts at the first sign
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some((number, _)) = text.split_once('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: trims the number
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.trim().parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: the sign is in the message
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {text}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: parses as u8
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u8>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value as u32))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}

// === reject: divides first
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount / 100 * self.value
    }
}

// === reject: rounds up
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        (amount * self.value).div_ceil(100)
    }
}

// === reject: floating-point numbers
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        (amount as f64 * (self.value as f64 / 100.0)) as u32
    }
}
