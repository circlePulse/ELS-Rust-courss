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
