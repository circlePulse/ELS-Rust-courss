// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a sorted map for the lines
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut errors: Vec<LineError> = Vec::new();
    let mut number = 0;
    for line in text.lines() {
        number += 1;
        let (guest, table) = match parse_line(line) {
            Ok(pair) => pair,
            Err(problem) => {
                errors.push(LineError { line: number, problem });
                continue;
            }
        };
        match seen.get(&guest).copied() {
            Some(first) => errors.push(LineError { line: number, problem: Problem::SameGuest { first } }),
            None => {
                seen.insert(guest.clone(), number);
                tables.entry(table).or_insert(Vec::new()).push(guest);
            }
        }
    }
    if errors.len() > 0 {
        return Err(errors);
    }
    Ok(tables)
}

// === accept: a list of the guests so far
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

fn first_line(seen: &[(String, usize)], guest: &str) -> Option<usize> {
    for (name, line) in seen {
        if name == guest {
            return Some(*line);
        }
    }
    None
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut seen = Vec::new();
    let mut errors = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Err(problem) => errors.push(LineError { line: i + 1, problem }),
            Ok((guest, table)) => {
                if let Some(first) = first_line(&seen, &guest) {
                    errors.push(LineError { line: i + 1, problem: Problem::SameGuest { first } });
                    continue;
                }
                seen.push((guest.clone(), i + 1));
                tables.entry(table).or_insert(Vec::new()).push(guest);
            }
        }
    }
    if errors.is_empty() { Ok(tables) } else { Err(errors) }
}

// === accept: a function for one line
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

fn check(line: &str, number: usize, seen: &mut HashMap<String, usize>) -> Result<(String, u32), Problem> {
    let (guest, table) = parse_line(line)?;
    if let Some(first) = seen.get(&guest) {
        return Err(Problem::SameGuest { first: *first });
    }
    seen.insert(guest.clone(), number);
    Ok((guest, table))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    let mut seen = HashMap::new();
    let mut errors = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match check(line, i + 1, &mut seen) {
            Ok((guest, table)) => tables.entry(table).or_default().push(guest),
            Err(problem) => errors.push(LineError { line: i + 1, problem }),
        }
    }
    if errors.is_empty() { Ok(tables) } else { Err(errors) }
}

// === accept: entry says whether the guest is new
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut lines = std::collections::HashMap::new();
    let mut errors = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                let first = *lines.entry(guest.clone()).or_insert(line_number);
                if first == line_number {
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                } else {
                    errors.push(LineError { line: line_number, problem: Problem::SameGuest { first } });
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() { Ok(tables) } else { Err(errors) }
}

// === accept: contains_key and an index
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    let mut first_lines: HashMap<String, usize> = HashMap::new();
    let mut errors = vec![];
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok((guest, table)) => {
                if first_lines.contains_key(&guest) {
                    let first = first_lines[&guest];
                    errors.push(LineError { line: i + 1, problem: Problem::SameGuest { first } });
                } else {
                    if let Some(guests) = tables.get_mut(&table) {
                        guests.push(guest.clone());
                    } else {
                        tables.insert(table, vec![guest.clone()]);
                    }
                    first_lines.insert(guest, i + 1);
                }
            }
            Err(problem) => {
                errors.push(LineError { line: i + 1, problem });
            }
        }
    }
    if !errors.is_empty() {
        Err(errors)
    } else {
        Ok(tables)
    }
}

// === accept: two rounds
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut good = Vec::new();
    let mut errors = Vec::new();
    let mut seen = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok((guest, table)) => match seen.insert(guest.clone(), i + 1) {
                None => good.push((guest, table)),
                Some(first) => {
                    seen.insert(guest, first);
                    errors.push(LineError { line: i + 1, problem: Problem::SameGuest { first } });
                }
            },
            Err(problem) => errors.push(LineError { line: i + 1, problem }),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut tables = BTreeMap::new();
    for (guest, table) in good {
        tables.entry(table).or_insert(Vec::new()).push(guest);
    }
    Ok(tables)
}

// === accept: references as keys
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let results: Vec<_> = text.lines().map(parse_line).collect();
    let mut seen: HashMap<&str, usize> = HashMap::new();
    let mut tables: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    let mut errors = Vec::new();
    for (i, result) in results.iter().enumerate() {
        let line = i + 1;
        match result {
            Ok((guest, table)) => match seen.get(guest.as_str()) {
                Some(&first) => errors.push(LineError { line, problem: Problem::SameGuest { first } }),
                None => {
                    seen.insert(guest, line);
                    tables.entry(*table).or_default().push(guest.clone());
                }
            },
            Err(Problem::NoComma) => errors.push(LineError { line, problem: Problem::NoComma }),
            Err(Problem::NoTable(text)) => errors.push(LineError { line, problem: Problem::NoTable(text.clone()) }),
            Err(Problem::SameGuest { first }) => errors.push(LineError { line, problem: Problem::SameGuest { first: *first } }),
        }
    }
    if errors.is_empty() { Ok(tables) } else { Err(errors) }
}

// === accept: searches the lines above
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok((guest, table)) => {
                let mut first = None;
                for (k, above) in text.lines().enumerate() {
                    if k == i {
                        break;
                    }
                    if let Ok((other, _)) = parse_line(above) {
                        if other == guest {
                            first = Some(k + 1);
                            break;
                        }
                    }
                }
                if let Some(first) = first {
                    errors.push(LineError { line: i + 1, problem: Problem::SameGuest { first } });
                } else {
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: i + 1, problem }),
        }
    }
    if errors.is_empty() { Ok(tables) } else { Err(errors) }
}

// === accept: an Option for the errors
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    match errors.len() {
        0 => Ok(tables),
        _ => Err(errors),
    }
}

// === accept: vec! for a new table
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(vec![]).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: lines from 0
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: stops at the first error
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => {
                errors.push(LineError { line: line_number, problem });
                break;
            }
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: ignores a second entry
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let _ = first;
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: the line above instead of the first
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: (*first).max(line_number - 1) };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: the latest line of the guest
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.insert(guest.clone(), line_number) {
                    let problem = Problem::SameGuest { first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: compares the tables too
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&format!("{guest},{table}")) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(format!("{guest},{table}"), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: wrong lines count as the first
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => {
                if let Some((guest, _)) = line.split_once(',') {
                    first_lines.entry(guest.trim().to_string()).or_insert(line_number);
                }
                errors.push(LineError { line: line_number, problem });
            }
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: skips empty lines
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        if line.is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: the good tables in spite of errors
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() || !tables.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: ignores upper and lower case
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest.to_lowercase()) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.to_lowercase(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: the same guest errors at the end
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut same = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    same.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    errors.append(&mut same);
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: sorts the guests
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    let guests = tables.entry(table).or_insert(Vec::new());
                    guests.push(guest);
                    guests.sort();
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}

// === reject: a guest without a name is a problem
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if guest.is_empty() {
                    errors.push(LineError { line: line_number, problem: Problem::NoComma });
                    continue;
                }
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}
