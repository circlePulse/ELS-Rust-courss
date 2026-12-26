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
    let first_lines: HashMap<String, usize> = HashMap::new();
    for line in text.lines() {
        let (guest, table) = parse_line(line)?;
        if !first_lines.contains_key(&guest) {
            tables.entry(table).or_insert(Vec::new()).push(guest);
        }
    }
    Ok(tables)
}
