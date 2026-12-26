use std::fmt;

#[derive(Debug, PartialEq)]
pub struct Boat {
    pub name: String,
    pub seats: u32,
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoName,
    NotANumber(String),
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

// Write Display for Problem here.

pub fn parse_line(line: &str) -> Boat {
    let (name, seats) = line.split_once(',').unwrap();
    let seats = seats.trim().parse::<u32>().unwrap();
    Boat { name: name.trim().to_string(), seats }
}

pub fn parse_boats(text: &str) -> Vec<Boat> {
    let mut boats = Vec::new();
    for line in text.lines() {
        boats.push(parse_line(line));
    }
    boats
}
