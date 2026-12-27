use std::fmt::Display;

pub fn limit<T: PartialOrd>(value: T, low: T, high: T) -> T {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

pub fn without_repeats<T: PartialEq + Clone>(items: &[T]) -> Vec<T> {
    let mut result = Vec::new();
    for item in items {
        if !result.contains(item) {
            result.push(item.clone());
        }
    }
    result
}

pub fn joined<T: Display>(items: &[T], separator: &str) -> String {
    let mut text = String::new();
    for item in items {
        text += &format!("{item}{separator}");
    }
    text
}
