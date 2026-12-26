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

// Write seating here.
