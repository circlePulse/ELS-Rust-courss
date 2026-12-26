// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a match in the loop
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        match side.parse::<u32>() {
            Ok(number) => volume *= number,
            Err(error) => return Err(error),
        }
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === accept: the type of the variable
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume: u32 = 1;
    for side in text.split("x") {
        let side: u32 = side.parse()?;
        volume = volume * side;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === accept: a list first
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut sides = Vec::new();
    for side in text.split('x') {
        sides.push(side.parse::<u32>()?);
    }
    let mut volume = 1;
    for side in &sides {
        volume *= side;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === accept: a chain
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    text.split('x').map(|side| side.parse::<u32>()).product()
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === accept: collect, then multiply
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let sides = text.split('x').map(str::parse::<u32>).collect::<Result<Vec<_>, _>>()?;
    Ok(sides.iter().product())
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === accept: cuts by hand
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    match text.find('x') {
        None => text.parse::<u32>(),
        Some(place) => {
            let first = text[..place].parse::<u32>()?;
            Ok(first * volume(&text[place + 1..])?)
        }
    }
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === accept: try_fold
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    text.split('x').try_fold(1, |volume, side| Ok(volume * side.parse::<u32>()?))
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === accept: two matches
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    match check_name(name) {
        Ok(()) => {}
        Err(error) => return Err(error),
    }
    match read_age(age) {
        Ok(age) => Ok(format!("{name} swims in group {}", age / 6)),
        Err(error) => Err(error),
    }
}

// === accept: if let for the first check
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    if let Err(error) = check_name(name) {
        return Err(error);
    }
    let group = read_age(age)? / 6;
    Ok(name.to_string() + " swims in group " + &group.to_string())
}

// === accept: and_then
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name).and_then(|()| read_age(age)).map(|age| format!("{name} swims in group {}", age / 6))
}

// === reject: 0 for a wrong side
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>().unwrap_or(0);
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: skips a wrong side
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        if let Ok(number) = side.parse::<u32>() {
            volume *= number;
        }
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: unwraps
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>().unwrap();
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: adds the sides
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 0;
    for side in text.split('x') {
        volume += side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: starts with 0
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 0;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: trims the sides
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.trim().parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: returns inside the loop
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
        return Ok(volume);
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: the last error
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut result = Ok(1);
    for side in text.split('x') {
        match side.parse::<u32>() {
            Ok(number) => {
                if let Ok(volume) = result {
                    result = Ok(volume * number);
                }
            }
            Err(error) => result = Err(error),
        }
    }
    result
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: stops at 0
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        if volume == 0 {
            break;
        }
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: the age first
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    let age = read_age(age)?;
    check_name(name)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: ignores the name
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    let _ = check_name(name);
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: an own message
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let Ok(age) = read_age(age) else {
        return Err(format!("not an age: {age}"));
    };
    Ok(format!("{name} swims in group {}", age / 6))
}

// === reject: the sides as u8
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u8>()? as u32;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}
