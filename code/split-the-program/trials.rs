// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: imports the modules
use exercise::{report, votes};

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    print!("{}", report::table(&votes::count_votes(text)));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === accept: whole paths
fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = exercise::votes::count_votes(text);
    print!("{}", exercise::report::table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === accept: modules inside lib.rs, except for report
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;

pub mod votes {
    use std::collections::BTreeMap;

    pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
        let mut votes = BTreeMap::new();
        for line in text.lines() {
            let drink = line.trim();
            if !drink.is_empty() {
                *votes.entry(drink.to_string()).or_insert(0) += 1;
            }
        }
        votes
    }
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === accept: bar after table
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

// === accept: repeat for the bar
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String { "#".repeat(count as usize) }

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === accept: the whole path to the map
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
pub fn count_votes(text: &str) -> std::collections::BTreeMap<String, u32> {
    let mut votes = std::collections::BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === accept: a loop that prints each line
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let votes = count_votes("tea\nmilk\ntea\n\nwater\ntea\nmilk\n");
    for line in table(&votes).lines() {
        println!("{line}");
    }
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === accept: a third module that nobody asked for
use exercise::run::run;

fn main() {
    run();
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
pub mod run;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}
// --- file: src/run.rs
use crate::report::table;
use crate::votes::count_votes;

pub fn run() {
    let votes = count_votes("tea\nmilk\ntea\n\nwater\ntea\nmilk\n");
    print!("{}", table(&votes));
}

// === accept: comments and doc comments
//! Counts votes. The fn count_votes is in the library.

use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
//! Votes for drinks.

/// Turns votes into text.
pub mod report;
/// Counts them.
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === accept: module folders
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes/mod.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === accept: a test module in the library
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        assert!(count_votes("").is_empty());
    }
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: nothing has moved, but the library has it too
use std::collections::BTreeMap;

fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: bar is still in main.rs
use exercise::report::table;
use exercise::votes::count_votes;

#[allow(dead_code)]
fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: mod lines in main.rs
mod report;
mod votes;

use report::table;
use votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: bar is public
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

pub fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: bar is public in the crate
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

pub(crate) fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: report is private
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: votes isn't named
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: table is private
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: everything in one module
use exercise::votes::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: the program prints with an empty line
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    println!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: the program prints nothing
fn main() {}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: the program prints one line too few
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: counts empty lines
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if name != "-" {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: doesn't trim
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line;
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}

// === reject: the bar has one sign too many
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
// --- file: src/lib.rs
pub mod report;
pub mod votes;
// --- file: src/votes.rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
// --- file: src/report.rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..=count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}
