use std::fmt::Display;

pub fn limit<T: Ord>(value: T, low: T, high: T) -> T {
    value.max(low).min(high)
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
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&item.to_string());
    }
    text
}
