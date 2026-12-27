// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: one loop for each distance
pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    for distance in 0..=2 {
        for command in commands {
            if strsim::levenshtein(word, command) == distance {
                return Some(command.to_string());
            }
        }
    }
    None
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === accept: min_by_key
use strsim::levenshtein;
pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    commands.iter().map(|c| (levenshtein(word, c), c)).filter(|(d, _)| *d <= 2).min_by_key(|(d, _)| *d).map(|(_, c)| c.to_string())
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === accept: a tuple in an Option
use strsim::levenshtein;
pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut best: Option<(usize, &str)> = None;
    for command in commands {
        let d = levenshtein(word, command);
        if d > 2 { continue; }
        match best {
            Some((old, _)) if old <= d => {}
            _ => best = Some((d, *command)),
        }
    }
    let (_, command) = best?;
    Some(command.to_string())
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === accept: sorts
use strsim::levenshtein;
pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut list = vec![];
    for (i, c) in commands.iter().enumerate() { list.push((levenshtein(word, c), i)); }
    list.sort();
    let (d, i) = list.first()?;
    if *d <= 2 { Some(String::from(commands[*i])) } else { None }
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === accept: the generic function
use strsim::generic_levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = generic_levenshtein(&word.chars().collect::<Vec<_>>(), &command.chars().collect::<Vec<_>>());
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === accept: an exact version
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11.1"

// === accept: a table for the library
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies.strsim]
version = "0.11"

// === accept: another version is written with braces
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = { version = "0.11" }

// === accept: the first command as a start
pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut best = commands.first()?;
    for c in &commands[1..] {
        if strsim::levenshtein(word, c) < strsim::levenshtein(word, best) { best = c; }
    }
    if strsim::levenshtein(word, best) > 2 { return None; }
    Some(best.to_string())
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === accept: other names for the types
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === accept: a function of its own instead of the library
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut before = row[0];
        row[0] = i + 1;
        for j in 0..b.len() {
            let old = row[j + 1];
            row[j + 1] = if ca == b[j] { before } else { 1 + before.min(old).min(row[j]) };
            before = old;
        }
    }
    row[b.len()]
}

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = distance(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === accept: returns early for the same word
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    if commands.contains(&word) {
        return Some(word.to_string());
    }
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: a distance of 3
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 4;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: a distance of 1
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 2;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: the last one wins
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance <= smallest && distance < 3 {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: the first one that is close enough
pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    for command in commands { if strsim::levenshtein(word, command) <= 2 { return Some(command.to_string()); } }
    None
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: swapped letters count once
use strsim::osa_distance;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = osa_distance(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: damerau_levenshtein
use strsim::damerau_levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = damerau_levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: hamming
pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let Ok(distance) = strsim::hamming(word, command) else { continue; };
        if distance < smallest { smallest = distance; closest = Some(command.to_string()); }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: the similarity instead of the distance
pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut best = 0.5;
    for command in commands {
        let similar = strsim::normalized_levenshtein(word, command);
        if similar > best { best = similar; closest = Some(command.to_string()); }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: ignores capital letters
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(&word.to_lowercase(), command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: no suggestion for a correct word
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance > 0 && distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: only the same first letter
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if word.chars().next() == command.chars().next() && distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: compares bytes
use strsim::generic_levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = generic_levenshtein(word.as_bytes(), command.as_bytes());
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: panics for an empty list
pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut best = commands[0];
    for c in commands { if strsim::levenshtein(word, c) < strsim::levenshtein(word, best) { best = c; } }
    if strsim::levenshtein(word, best) > 2 { None } else { Some(best.to_string()) }
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"

// === reject: the library is misspelled
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsims = "0.11"

// === reject: the line is above [dependencies]
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

strsim = "0.11"
[dependencies]

// === reject: the shortest one wins if they are equally close
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    let mut sorted = commands.to_vec();
    sorted.sort_by_key(|c| c.len());
    for command in sorted {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
// --- file: Cargo.toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"
