// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: let else everywhere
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
    let Some((name, seats)) = line.split_once(',') else {
        return Err(Problem::NoComma);
    };
    if name.trim() == "" {
        return Err(Problem::NoName);
    }
    let Ok(number) = seats.trim().parse() else {
        return Err(Problem::NotANumber(seats.trim().to_string()));
    };
    Ok(Boat { name: name.trim().to_string(), seats: number })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    let mut line_number = 0;
    for line in text.lines() {
        line_number += 1;
        match parse_line(line) {
            Err(problem) => return Err(LineError { line: line_number, problem }),
            Ok(boat) => boats.push(boat),
        }
    }
    Ok(boats)
}

// === accept: a match for everything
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
    match line.split_once(',') {
        None => Err(Problem::NoComma),
        Some((name, seats)) => {
            let name = name.trim().to_string();
            if name.is_empty() {
                return Err(Problem::NoName);
            }
            match seats.trim().parse::<u32>() {
                Ok(seats) => Ok(Boat { name, seats }),
                Err(_) => Err(Problem::NotANumber(String::from(seats.trim()))),
            }
        }
    }
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === accept: map_err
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
    for (i, line) in text.lines().enumerate() {
        boats.push(parse_line(line).map_err(|problem| LineError { line: i + 1, problem })?);
    }
    Ok(boats)
}

// === accept: collect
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
    text.lines().zip(1..).map(|(line, number)| parse_line(line).map_err(|problem| LineError { line: number, problem })).collect()
}

// === accept: write_str in Display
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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::NoComma => f.write_str("there is no comma"),
            Problem::NoName => f.write_str("the name is missing"),
            Self::NotANumber(text) => write!(f, "not a number: {}", text),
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
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === accept: a string first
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
        let message = match self {
            Problem::NoComma => String::from("there is no comma"),
            Problem::NoName => String::from("the name is missing"),
            Problem::NotANumber(text) => format!("not a number: {text}"),
        };
        write!(f, "{message}")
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
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === accept: write and Ok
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
            Problem::NoComma => write!(f, "there is no comma")?,
            Problem::NoName => write!(f, "the name is missing")?,
            Problem::NotANumber(text) => {
                write!(f, "not a number: ")?;
                write!(f, "{text}")?;
            }
        }
        Ok(())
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
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === accept: find and slices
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
    let Some(comma) = line.find(',') else {
        return Err(Problem::NoComma);
    };
    let name = line[..comma].trim();
    let rest = line[comma + 1..].trim();
    if name.len() == 0 {
        return Err(Problem::NoName);
    }
    if let Ok(seats) = rest.parse::<u32>() {
        Ok(Boat { name: name.to_string(), seats })
    } else {
        Err(Problem::NotANumber(rest.to_string()))
    }
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === accept: a loop over the indexes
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
    let mut lines = Vec::new();
    for line in text.lines() {
        lines.push(line);
    }
    let mut boats = Vec::new();
    for i in 0..lines.len() {
        let result = parse_line(lines[i]);
        if let Err(problem) = result {
            return Err(LineError { line: i + 1, problem });
        }
        boats.push(result.unwrap());
    }
    Ok(boats)
}

// === accept: From for a pair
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

impl From<(usize, Problem)> for LineError {
    fn from((i, problem): (usize, Problem)) -> LineError {
        LineError { line: i + 1, problem }
    }
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => Err((i, problem))?,
        }
    }
    Ok(boats)
}

// === reject: lines from 0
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
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i, problem }),
        }
    }
    Ok(boats)
}

// === reject: the last problem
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
    let mut last = None;
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => last = Some(LineError { line: i + 1, problem }),
        }
    }
    match last {
        Some(error) => Err(error),
        None => Ok(boats),
    }
}

// === reject: skips empty lines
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
    for (i, line) in text.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === reject: counts only the good lines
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
    for (i, line) in text.lines().filter(|line| !line.is_empty()).enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: boats.len() + 1 + i * 0, problem }),
        }
    }
    Ok(boats)
}

// === reject: skips wrong lines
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

// === reject: doesn't check the name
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
    let Ok(seats) = seats.parse::<u32>() else {
        return Err(Problem::NotANumber(seats.to_string()));
    };
    Ok(Boat { name: name.to_string(), seats })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === reject: checks the number first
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
    let Ok(number) = seats.trim().parse::<u32>() else {
        return Err(Problem::NotANumber(seats.trim().to_string()));
    };
    if name.trim().is_empty() {
        return Err(Problem::NoName);
    }
    Ok(Boat { name: name.trim().to_string(), seats: number })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === reject: the name keeps its spaces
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
    let seats = seats.trim();
    if name.trim().is_empty() {
        return Err(Problem::NoName);
    }
    let Ok(seats) = seats.parse::<u32>() else {
        return Err(Problem::NotANumber(seats.to_string()));
    };
    Ok(Boat { name: name.to_string(), seats })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === reject: the problem keeps the spaces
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
    if name.is_empty() {
        return Err(Problem::NoName);
    }
    let Ok(seats) = seats.trim().parse::<u32>() else {
        return Err(Problem::NotANumber(seats.to_string()));
    };
    Ok(Boat { name: name.to_string(), seats })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === reject: cuts at the last comma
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
    let (name, seats) = line.rsplit_once(',').ok_or(Problem::NoComma)?;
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
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === reject: a period in the message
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
            Problem::NoComma => write!(f, "there is no comma."),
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
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === reject: Debug in the message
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
            Problem::NotANumber(text) => write!(f, "not a number: {text:?}"),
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
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}

// === reject: println instead of write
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
            Problem::NoName => {
                println!("the name is missing");
                Ok(())
            }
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
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}
