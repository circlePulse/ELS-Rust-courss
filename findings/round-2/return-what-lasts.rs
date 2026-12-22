// === reject: label writes numbers from 1000 on with a comma
pub fn label(name: &String, number: i32) -> String {
    if number >= 1000 {
        return format!("{},{:03}. {name}", number / 1000, number % 1000);
    }
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label leaves out the space if the name is empty
pub fn label(name: &String, number: i32) -> String {
    if name.is_empty() { format!("{number}.") } else { format!("{number}. {name}") }
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: first gives the name that comes first in the alphabet
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().min().unwrap()
}

// === reject: first gives the shortest name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().min_by_key(|name| name.len()).unwrap()
}

// === reject: first gives the longest name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let mut best = &names[0];
    for name in names {
        if name.len() > best.len() {
            best = name;
        }
    }
    best
}

// === reject: label pads the number to two places
pub fn label(name: &String, number: i32) -> String {
    format!("{number:2}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label cuts the name at 500 letters
pub fn label(name: &String, number: i32) -> String {
    let name: String = name.chars().take(500).collect();
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: first skips names that start with a space
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().find(|name| !name.starts_with(' ')).unwrap_or(&names[0])
}

// === reject: first clones at most 255 bytes
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    names[0].chars().take(255).collect()
}
