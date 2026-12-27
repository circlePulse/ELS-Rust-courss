// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: min and max by hand
use std::fmt::Display;

pub fn limit<T: PartialOrd>(value: T, low: T, high: T) -> T {
    let at_least = if value < low { low } else { value };
    if at_least > high { high } else { at_least }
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

// === accept: returns early
use std::fmt::Display;

pub fn limit<T: PartialOrd>(value: T, low: T, high: T) -> T {
    if value < low {
        return low;
    }
    if value > high {
        return high;
    }
    value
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

// === accept: with <= and >=
use std::fmt::Display;

pub fn limit<T: PartialOrd>(value: T, low: T, high: T) -> T {
    if value <= low {
        low
    } else if value >= high {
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
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&item.to_string());
    }
    text
}

// === accept: where for all bounds
use std::fmt::Display;

pub fn limit<T>(value: T, low: T, high: T) -> T
where
    T: PartialOrd,
{
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

pub fn without_repeats<T>(items: &[T]) -> Vec<T>
where
    T: Clone + PartialEq,
{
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

// === accept: two loops for the repeats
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
    let mut result: Vec<T> = Vec::new();
    for item in items {
        let mut known = false;
        for old in &result {
            if old == item {
                known = true;
            }
        }
        if !known {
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

// === accept: looks at the part of the slice before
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
    let mut result = vec![];
    for i in 0..items.len() {
        if !items[..i].contains(&items[i]) {
            result.push(items[i].clone());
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

// === accept: to_vec and remove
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
    let mut result = items.to_vec();
    let mut i = 0;
    while i < result.len() {
        if result[..i].contains(&result[i]) {
            result.remove(i);
        } else {
            i += 1;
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

// === accept: impl Display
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

pub fn joined(items: &[impl Display], separator: &str) -> String {
    let mut text = String::new();
    for item in items {
        if !std::ptr::eq(item, &items[0]) {
            text += separator;
        }
        text += &format!("{item}");
    }
    text
}

// === accept: collect and join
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
    let texts: Vec<String> = items.iter().map(|item| item.to_string()).collect();
    texts.join(separator)
}

// === accept: the first one is separate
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
    let Some(first) = items.first() else {
        return String::new();
    };
    let mut text = first.to_string();
    for item in &items[1..] {
        text = format!("{text}{separator}{item}");
    }
    text
}

// === accept: other names for the type parameters
use std::fmt::Display;

pub fn limit<Value: PartialOrd>(value: Value, low: Value, high: Value) -> Value {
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
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&item.to_string());
    }
    text
}

// === accept: ToString as the bound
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

pub fn joined<T: ToString>(items: &[T], separator: &str) -> String {
    let mut text = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&item.to_string());
    }
    text
}

// === reject: limit swaps the borders
use std::fmt::Display;

pub fn limit<T: PartialOrd>(value: T, low: T, high: T) -> T {
    if value < low {
        high
    } else if value > high {
        low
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
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&item.to_string());
    }
    text
}

// === reject: limit ignores the lower border
use std::fmt::Display;

pub fn limit<T: PartialOrd>(value: T, _low: T, high: T) -> T {
    if value > high { high } else { value }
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

// === reject: limit needs Ord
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

// === reject: limit needs Copy
use std::fmt::Display;

pub fn limit<T: PartialOrd + Copy>(value: T, low: T, high: T) -> T {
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
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&item.to_string());
    }
    text
}

// === reject: limit only for f64
use std::fmt::Display;

pub fn limit(value: f64, low: f64, high: f64) -> f64 {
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

// === reject: only repeats side by side are removed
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
    let mut result: Vec<T> = Vec::new();
    for item in items {
        if result.last() != Some(item) {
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

// === reject: the last one of each is kept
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
    for i in 0..items.len() {
        if !items[i + 1..].contains(&items[i]) {
            result.push(items[i].clone());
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

// === reject: only items that never repeat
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
    for (i, item) in items.iter().enumerate() {
        if !items[..i].contains(item) && !items[i + 1..].contains(item) {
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

// === reject: the repeats need an order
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

pub fn without_repeats<T: Ord + Clone>(items: &[T]) -> Vec<T> {
    let mut result = items.to_vec();
    result.sort();
    result.dedup();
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

// === reject: a hash set
use std::fmt::Display;

use std::collections::HashSet;
use std::hash::Hash;

pub fn limit<T: PartialOrd>(value: T, low: T, high: T) -> T {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

pub fn without_repeats<T: Eq + Hash + Clone>(items: &[T]) -> Vec<T> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for item in items {
        if seen.insert(item) {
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

// === reject: a separator at the end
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

// === reject: no separator while the text is empty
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
        if !text.is_empty() {
            text += separator;
        }
        text += &item.to_string();
    }
    text
}

// === reject: trims the separator at the end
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
    text.trim_end_matches(separator).to_string()
}

// === reject: always a comma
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

pub fn joined<T: Display>(items: &[T], _separator: &str) -> String {
    let mut text = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(", ");
        }
        text.push_str(&item.to_string());
    }
    text
}

// === reject: prints with Debug
use std::fmt::Debug;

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

pub fn joined<T: Debug>(items: &[T], separator: &str) -> String {
    let mut text = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&format!("{item:?}"));
    }
    text
}
