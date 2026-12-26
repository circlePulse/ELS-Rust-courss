use std::num::ParseIntError;

// Write volume here.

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

// Write sign_up here.
