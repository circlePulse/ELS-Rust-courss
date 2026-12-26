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
            Err(problem) => return Err(vec![LineError { line: line_number, problem }]),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}
