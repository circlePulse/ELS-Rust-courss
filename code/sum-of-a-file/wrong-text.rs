use std::error::Error;
use std::fmt;
use std::fs;

#[derive(Debug)]
pub struct TooHeavy(pub u32);

impl fmt::Display for TooHeavy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} kg is more than 1000 kg", self.0)
    }
}

impl Error for TooHeavy {}

pub fn total_weight(path: &str) -> Result<u32, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(format!("{sum} kg is more than 1000 kg").into());
    }
    Ok(sum)
}
