// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: Self in From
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
    fn from(error: io::Error) -> Self {
        Self::File(error)
    }
}

impl From<ParseIntError> for SettingError {
    fn from(value: ParseIntError) -> Self {
        Self::NotANumber(value)
    }
}

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path)?;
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

// === accept: the type of the variable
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
    let value: u32 = fs::read_to_string(path)?.trim().parse()?;
    if value <= 100 {
        Ok(value)
    } else {
        Err(SettingError::TooLarge(value))
    }
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}

// === accept: a match with a range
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
    let text = fs::read_to_string(path)?;
    match text.trim().parse::<u32>()? {
        value @ 0..=100 => Ok(value),
        value => Err(SettingError::TooLarge(value)),
    }
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}

// === accept: matches instead of ?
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
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return Err(SettingError::File(error)),
    };
    match text.trim().parse::<u32>() {
        Ok(value) => {
            if value > 100 {
                return Err(SettingError::TooLarge(value));
            }
            Ok(value)
        }
        Err(error) => Err(SettingError::NotANumber(error)),
    }
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}

// === accept: map_err with the variants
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
    let text = fs::read_to_string(path).map_err(SettingError::File)?;
    let value = text.trim().parse::<u32>().map_err(SettingError::NotANumber)?;
    check(value)
}

fn check(value: u32) -> Result<u32, SettingError> {
    if value > 100 { Err(SettingError::TooLarge(value)) } else { Ok(value) }
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    let value = check(value)?;
    Ok(fs::write(path, value.to_string() + "\n")?)
}

// === accept: into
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
    let text = fs::read_to_string(path)?;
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
    match fs::write(path, format!("{value}\n")) {
        Ok(()) => Ok(()),
        Err(error) => Err(error.into()),
    }
}

// === accept: from by hand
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
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value <= 100 {
        if let Err(error) = fs::write(path, format!("{value}\n")) {
            return Err(SettingError::from(error));
        }
        return Ok(());
    }
    Err(SettingError::TooLarge(value))
}

// === accept: a file handle
use std::io::Write;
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
    let text = fs::read_to_string(path)?;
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
    let mut file = fs::File::create(path)?;
    writeln!(file, "{value}")?;
    Ok(())
}

// === accept: a constant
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

const MAX: u32 = 100;

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path)?;
    let text = text.trim();
    let value = text.parse::<u32>()?;
    if value > MAX { Err(SettingError::TooLarge(value)) } else { Ok(value) }
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}

// === accept: Into for the other direction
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
        return SettingError::NotANumber(error);
    }
}

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    match value {
        0..=100 => {
            fs::write(path, [value.to_string().as_bytes(), b"\n"].concat())?;
            Ok(())
        }
        _ => Err(SettingError::TooLarge(value)),
    }
}

// === reject: forgets to trim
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
    let text = fs::read_to_string(path)?;
    let value = text.parse::<u32>()?;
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

// === reject: 100 is too large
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
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    if value >= 100 {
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

// === reject: no range in load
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
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}

// === reject: limits the value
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
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    Ok(value.min(100))
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}

// === reject: a default for a missing file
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

// === reject: a missing file is empty text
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
    let text = fs::read_to_string(path).unwrap_or_default();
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

// === reject: parses as u8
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
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u8>()? as u32;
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

// === reject: the first word only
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
    let text = fs::read_to_string(path)?;
    let value = text.split_whitespace().next().unwrap_or("").parse::<u32>()?;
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

// === reject: writes before it checks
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
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    fs::write(path, format!("{value}\n"))?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(())
}

// === reject: no newline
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
    let text = fs::read_to_string(path)?;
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
    fs::write(path, value.to_string())?;
    Ok(())
}

// === reject: no check in save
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
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}

// === reject: ignores the error of write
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
    let text = fs::read_to_string(path)?;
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
    let _ = fs::write(path, format!("{value}\n"));
    Ok(())
}

// === reject: panics for an unknown file error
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
        if error.kind() == io::ErrorKind::NotFound { SettingError::File(error) } else { panic!("{error}") }
    }
}

impl From<ParseIntError> for SettingError {
    fn from(error: ParseIntError) -> SettingError {
        SettingError::NotANumber(error)
    }
}

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path)?;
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

// === reject: the errors are swapped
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
    fn from(_: io::Error) -> SettingError {
        SettingError::TooLarge(0)
    }
}

impl From<ParseIntError> for SettingError {
    fn from(error: ParseIntError) -> SettingError {
        SettingError::NotANumber(error)
    }
}

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path)?;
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

// === reject: the first line only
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
    let text = fs::read_to_string(path)?;
    let line = text.trim().lines().next().unwrap_or("");
    let value = line.trim().parse::<u32>()?;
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
