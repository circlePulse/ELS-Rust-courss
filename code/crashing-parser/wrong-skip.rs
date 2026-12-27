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

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Problem::NoComma => write!(f, "there is no comma"),
            Problem::NoName => write!(f, "the name is missing"),
            Problem::NotANumber(text) => write!(f, "not a number: {text}"),
        }
    }
}

pub fn parse_line(line: &str) -> Result<Boat, Problem> {
    let (name, seats) = line.split_once(',').ok_or(Problem::NoComma)?;
    let name = name.trim();
    let seats = seats.trim();
    if name.is_empty() {
        return Err(Problem::NoName);
    }
    let Ok(seats) = seats.parse::<u32>() else {
        return Err(Problem::NotANumber(seats.to_string()));
    };
    Ok(Boat { name: name.to_string(), seats })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for line in text.lines() {
        if let Ok(boat) = parse_line(line) {
            boats.push(boat);
        }
    }
    Ok(boats)
}
