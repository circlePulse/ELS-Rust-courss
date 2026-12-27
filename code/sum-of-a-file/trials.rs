// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a function for the limit and ?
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

fn check(sum: u32) -> Result<(), TooHeavy> {
    if sum > 1000 { Err(TooHeavy(sum)) } else { Ok(()) }
}

pub fn total_weight(path: &str) -> Result<u32, Box<dyn Error>> {
    let mut sum = 0;
    for line in fs::read_to_string(path)?.lines() {
        let kilos: u32 = line.trim().parse()?;
        sum += kilos;
    }
    check(sum)?;
    Ok(sum)
}

// === accept: into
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
        return Err(TooHeavy(sum).into());
    }
    Ok(sum)
}

// === accept: ? on an Err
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
        Err(TooHeavy(sum))?;
    }
    Ok(sum)
}

// === accept: a match for reading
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
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return Err(Box::new(error)),
    };
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === accept: sum with an iterator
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
    let numbers: Result<Vec<u32>, _> = text.lines().map(|line| line.trim().parse::<u32>()).collect();
    let sum: u32 = numbers?.iter().sum();
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === accept: a BufReader
use std::error::Error;
use std::fmt;
use std::fs;
use std::io::{self, BufRead};

#[derive(Debug)]
pub struct TooHeavy(pub u32);

impl fmt::Display for TooHeavy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} kg is more than 1000 kg", self.0)
    }
}

impl Error for TooHeavy {}

pub fn total_weight(path: &str) -> Result<u32, Box<dyn Error>> {
    let file = io::BufReader::new(fs::File::open(path)?);
    let mut sum = 0;
    for line in file.lines() {
        sum += line?.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === accept: the message in pieces
use std::error::Error;
use std::fmt;
use std::fs;

#[derive(Debug)]
pub struct TooHeavy(pub u32);

impl fmt::Display for TooHeavy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} kg", self.0)?;
        write!(f, " is more than 1000 kg")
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
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === accept: Debug by hand
use std::error::Error;
use std::fmt;
use std::fs;

pub struct TooHeavy(pub u32);

impl fmt::Debug for TooHeavy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "TooHeavy({})", self.0)
    }
}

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
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === accept: Send and Sync are not in the signature, but a constant is
use std::error::Error;
use std::fmt;
use std::fs;

const LIMIT: u32 = 1000;

#[derive(Debug, Clone, Copy, PartialEq)]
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
    if sum > LIMIT {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === accept: if and else at the end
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
        Err(Box::new(TooHeavy(sum)))
    } else {
        Ok(sum)
    }
}

// === accept: full paths
use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub struct TooHeavy(pub u32);

impl fmt::Display for TooHeavy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} kg is more than 1000 kg", self.0)
    }
}

impl Error for TooHeavy {}

pub fn total_weight(path: &str) -> Result<u32, Box<dyn Error>> {
    let text = std::fs::read_to_string(path)?;
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: 1000 is too much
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
    if sum >= 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: lines that aren't numbers are left out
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
        if let Ok(kilos) = line.trim().parse::<u32>() {
            sum += kilos;
        }
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: empty lines are left out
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
        if line.trim().is_empty() {
            continue;
        }
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: doesn't trim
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
        sum += line.parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: a missing file is empty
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
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: a String as the error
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

// === reject: the message of parse as a String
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
        let Ok(kilos) = line.trim().parse::<u32>() else {
            return Err(format!("not a number: {line}").into());
        };
        sum += kilos;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: panics if the file is missing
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
    let text = fs::read_to_string(path).unwrap();
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: the limit for each parcel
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
        let kilos = line.trim().parse::<u32>()?;
        if kilos > 1000 {
            return Err(Box::new(TooHeavy(kilos)));
        }
        sum += kilos;
    }
    Ok(sum)
}

// === reject: stops at the first line above the limit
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
        if sum > 1000 {
            return Err(Box::new(TooHeavy(sum)));
        }
    }
    Ok(sum)
}

// === reject: the wrong message
use std::error::Error;
use std::fmt;
use std::fs;

#[derive(Debug)]
pub struct TooHeavy(pub u32);

impl fmt::Display for TooHeavy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} is too heavy", self.0)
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
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: always the same file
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

pub fn total_weight(_path: &str) -> Result<u32, Box<dyn Error>> {
    let text = fs::read_to_string("parcels.txt")?;
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: without the trait Error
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


pub fn total_weight(path: &str) -> Result<u32, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(TooHeavy(sum).to_string().into());
    }
    Ok(sum)
}

// === reject: only the first line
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
    for line in text.lines().take(1) {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}

// === reject: reports how much is too much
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
        return Err(Box::new(TooHeavy(sum - 1000)));
    }
    Ok(sum)
}

// === reject: trims the whole text first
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
    for line in text.trim().lines() {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}
