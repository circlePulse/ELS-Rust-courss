pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Result<Percent, String> {
        if value > 100 {
            return Err(format!("{value} is more than 100 percent"));
        }
        Ok(Percent { value })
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
        Percent::new(value)
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}
