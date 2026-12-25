// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a while loop
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    let mut i = 0;
    while i < names.len() {
        if &names[i] == name {
            return Some(i);
        }
        i += 1;
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: counts along
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    let mut i = 0;
    for other in names {
        if other == name {
            return Some(i);
        }
        i += 1;
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: a variable for the result
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    let mut found = None;
    for i in 0..names.len() {
        if names[i] == name && found.is_none() {
            found = Some(i);
        }
    }
    found
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: backwards, so that the first one stays
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    let mut found = None;
    for i in (0..names.len()).rev() {
        if names[i] == name {
            found = Some(i);
        }
    }
    found
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: position
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    names.iter().position(|other| other == name)
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: enumerate
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for (i, other) in names.iter().enumerate() {
        if other == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: if and else
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() >= 2 {
        Some(levels[levels.len() - 1] - levels[0])
    } else {
        None
    }
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: a match on the length
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    match levels.len() {
        0 | 1 => None,
        n => Some(levels[n - 1] - levels[0]),
    }
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: first and last
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    match (levels.first(), levels.last()) {
        (Some(first), Some(last)) => Some(last - first),
        _ => None,
    }
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: a slice pattern
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    match levels {
        [first, .., last] => Some(last - first),
        _ => None,
    }
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: the question mark
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    let (first, rest) = levels.split_first()?;
    let last = rest.last()?;
    Some(last - first)
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === accept: if let in boat_name
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    if let Some(end) = line.find(',') {
        return &line[..end];
    }
    line
}

// === accept: split
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.split(',').next() {
        Some(name) => name,
        None => "",
    }
}

// === accept: split_once
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.split_once(',') {
        Some((name, _)) => name,
        None => line,
    }
}

// === accept: unwrap_or
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    let end = line.find(',').unwrap_or(line.len());
    &line[..end]
}

// === accept: a loop over the bytes
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    let bytes = line.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b',' {
            return &line[..i];
        }
    }
    line
}

// === accept: find with a string
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(",") {
        None => line,
        Some(comma) => &line[0..comma],
    }
}

// === reject: the last index
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    let mut found = None;
    for i in 0..names.len() {
        if names[i] == name {
            found = Some(i);
        }
    }
    found
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: counts from 1
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i + 1);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: returns 0 instead of None
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    Some(0)
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: skips the first name
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 1..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: skips the last name
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len().saturating_sub(1) {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: names that start the same
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i].starts_with(name) {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: ignores upper and lower case
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i].to_lowercase() == name.to_lowercase() {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: ignores spaces
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i].trim() == name.trim() {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: the first minus the last
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[0] - levels[levels.len() - 1])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: always positive
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some((levels[levels.len() - 1] - levels[0]).abs())
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: a change of 0 for one level
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: 0 for an empty list
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return Some(0);
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: None for no change
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    let difference = levels[levels.len() - 1] - levels[0];
    if difference == 0 { None } else { Some(difference) }
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: the first two levels only
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: the largest minus the smallest
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels.iter().max().unwrap() - levels.iter().min().unwrap())
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: needs three levels
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 3 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: with the comma
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..=end],
        None => line,
    }
}

// === reject: what follows the comma
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[end + 1..],
        None => line,
    }
}

// === reject: ends at the last comma
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.rfind(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: nothing without a comma
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => "",
    }
}

// === reject: ends at a space
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(' ') {
        Some(end) => &line[..end],
        None => line,
    }
}

// === reject: unwraps
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    &line[..line.find(',').unwrap()]
}

// === reject: counts characters
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    let mut count = 0;
    for letter in line.chars() {
        if letter == ',' {
            return &line[..count];
        }
        count += 1;
    }
    line
}

// === reject: trims the name
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => line[..end].trim(),
        None => line,
    }
}

// === reject: a comma at the start does not count
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(0) | None => line,
        Some(end) => &line[..end],
    }
}
