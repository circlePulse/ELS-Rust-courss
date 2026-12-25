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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
    }
}

// === accept: if let in report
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

pub fn report(levels: &[i32]) -> String {
    if let Some(difference) = change(levels) {
        return format!("changed by {}", difference);
    }
    "too few levels".to_string()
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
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

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
    }
}

// === reject: prints the Option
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

pub fn report(levels: &[i32]) -> String {
    format!("changed by {:?}", change(levels))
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

pub fn report(levels: &[i32]) -> String {
    format!("changed by {}", change(levels).unwrap())
}
