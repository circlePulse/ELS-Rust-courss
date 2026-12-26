use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum SettingError {
    File(io::Error),
    NotANumber(ParseIntError),
    TooLarge(u32),
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SettingError::File(error) => {
                write!(f, "file error: {error}")
            }
            SettingError::NotANumber(error) => {
                write!(f, "not a number: {error}")
            }
            SettingError::TooLarge(value) => {
                write!(f, "{value} is more than 100")
            }
        }
    }
}

impl From<io::Error> for SettingError {
    fn from(error: io::Error) -> SettingError {
        SettingError::File(error)
    }
}

impl From<ParseIntError> for SettingError {
    fn from(error: ParseIntError) -> SettingError {
        SettingError::NotANumber(error)
    }
}

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path).unwrap_or(String::from("50"));
    let value = text.trim().parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}
