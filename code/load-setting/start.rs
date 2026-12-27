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

// Write the two impl blocks for From here.

// Write load and save here.
