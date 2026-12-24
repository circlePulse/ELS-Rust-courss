// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: to_string instead of clone
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).to_string();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: clones the whole Vec
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let before = names.clone();
    let old = longest(&before);
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: pushes in both branches
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    if new.len() > old.len() {
        let message = format!("{new} is longer than {old}.");
        names.push(String::from(new));
        message
    } else {
        let message = format!("{new} isn't longer than {old}.");
        names.push(String::from(new));
        message
    }
}

// === accept: keeps the index of the longest
fn longest(names: &[String]) -> usize {
    let mut best = 0;
    for i in 0..names.len() {
        if names[i].len() > names[best].len() {
            best = i;
        }
    }
    best
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let best = longest(names);
    names.push(new.to_string());
    let old = &names[best];
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: looks at a slice without the new name
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    names.push(new.to_string());
    let old = longest(&names[..names.len() - 1]);
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: a mutable message
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    let mut message = format!("{new} isn't longer than {old}.");
    if new.len() > old.len() {
        message = format!("{new} is longer than {old}.");
    }
    names.push(new.to_string());
    return message;
}

// === accept: a word for the middle
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    let word = if new.len() > old.len() { "is" } else { "isn't" };
    let message = format!("{new} {word} longer than {old}.");
    names.push(new.to_owned());
    message
}

// === accept: a block for the borrow
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let message = {
        let old = longest(names);
        if new.len() > old.len() {
            format!("{new} is longer than {old}.")
        } else {
            format!("{new} isn't longer than {old}.")
        }
    };
    names.push(new.to_string());
    message
}

// === accept: a second function for the message
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

fn compare(new: &str, old: &str) -> String {
    if new.len() > old.len() {
        return format!("{new} is longer than {old}.");
    }
    format!("{new} isn't longer than {old}.")
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let message = compare(new, longest(names));
    names.push(new.to_string());
    message
}

// === accept: longest takes a &Vec
fn longest(names: &Vec<String>) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: longest returns a String
fn longest(names: &[String]) -> String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found.clone()
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: removes the new name and adds it again
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    names.push(new.to_string());
    let added = names.remove(names.len() - 1);
    let old = longest(names).clone();
    names.push(added);
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: inserts at the end
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    let end = names.len();
    names.insert(end, new.into());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: without a second function
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut old = names[0].clone();
    for name in names.iter() {
        if name.len() > old.len() {
            old = name.clone();
        }
    }
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: changes nothing
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: copies only the reference
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    let kept = old;
    names.push(new.to_string());
    if new.len() > kept.len() {
        format!("{new} is longer than {kept}.")
    } else {
        format!("{new} isn't longer than {kept}.")
    }
}

// === reject: keeps a slice of the string
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = &longest(names)[..];
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: clones the reference too late
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    names.push(new.to_string());
    let old = old.clone();
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: makes room first and still keeps the reference
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    names.reserve(1);
    let old = longest(names);
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: never pushes
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: pushes twice
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: puts the new name first
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.insert(0, new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: an equal length counts as longer
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.len() >= old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: the last of several long names
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() >= found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: counts characters
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.chars().count() > old.chars().count() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: takes the last name as the longest
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = names[names.len() - 1].clone();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: no full stop
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}")
    } else {
        format!("{new} isn't longer than {old}")
    }
}

// === reject: trims the new name
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let new = new.trim();
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: replaces the longest name
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    for i in 0..names.len() {
        if names[i] == old && new.len() > old.len() {
            names[i] = new.to_string();
        }
    }
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: names the new one twice
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {new}.")
    }
}

// === accept: an empty String that is filled
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut old = String::new();
    old.push_str(longest(names));
    names.push(String::from(new));
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: only the comparison before the push, and format! for the name
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let more = new.len() > longest(names).len();
    let old = format!("{}", longest(names));
    names.push(new.to_string());
    if more { format!("{new} is longer than {old}.") } else { format!("{new} isn't longer than {old}.") }
}

// === accept: split_last after the push
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    names.push(new.to_string());
    let (last, before) = names.split_last().unwrap();
    let old = longest(before);
    if last.len() > old.len() { format!("{last} is longer than {old}.") } else { format!("{last} isn't longer than {old}.") }
}

// === accept: iterators
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = names.iter().rev().max_by_key(|name| name.len()).unwrap().to_owned();
    names.push(new.into());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: takes the whole Vec out and puts it back
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut all = std::mem::take(names);
    let old = longest(&all).clone();
    all.push(new.to_string());
    *names = all;
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: builds a longer Vec
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut more: Vec<String> = Vec::new();
    for name in names.iter() {
        more.push(name.clone());
    }
    more.push(new.to_string());
    let old = longest(names).clone();
    *names = more;
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: returns early
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    if new.len() > old.len() {
        let message = format!("{new} is longer than {old}.");
        names.push(new.to_string());
        return message;
    }
    let message = format!("{new} isn't longer than {old}.");
    names.push(new.to_string());
    message
}

// === accept: the longest so far as an owned String, from empty
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut old = String::new();
    for name in names.iter() {
        if name.len() > old.len() {
            old = name.clone();
        }
    }
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: sorts a clone by length
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut sorted = names.clone();
    sorted.sort_by_key(|name| std::cmp::Reverse(name.len()));
    names.push(new.to_string());
    let old = &sorted[0];
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === accept: the message grows with push_str
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut message = new.to_string();
    let old = longest(names);
    if new.len() <= old.len() {
        message.push_str(" isn't longer than ");
    } else {
        message.push_str(" is longer than ");
    }
    message.push_str(old);
    message.push('.');
    names.push(new.to_string());
    message
}

// === accept: moves the longest out and puts it back at its index
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut at = 0;
    for i in 1..names.len() {
        if names[i].len() > names[at].len() {
            at = i;
        }
    }
    let old = names.remove(at);
    names.insert(at, old.clone());
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: compares the alphabet
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new > old.as_str() { format!("{new} is longer than {old}.") } else { format!("{new} isn't longer than {old}.") }
}

// === reject: names the two the other way round
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.len() > old.len() { format!("{new} is longer than {old}.") } else { format!("{old} is longer than {new}.") }
}

// === reject: is not instead of isn't
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.len() > old.len() { format!("{new} is longer than {old}.") } else { format!("{new} is not longer than {old}.") }
}

// === reject: pushes only a longer name
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    if new.len() > old.len() {
        names.push(new.to_string());
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: leaves out a name that is already there
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    if !names.contains(&new.to_string()) {
        names.push(new.to_string());
    }
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: pushes the longest name instead of the new one
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(old.clone());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: the longest is taken out and not put back
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut at = 0;
    for i in 1..names.len() {
        if names[i].len() > names[at].len() {
            at = i;
        }
    }
    let old = names.remove(at);
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: the longest ends up behind the others
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut at = 0;
    for i in 1..names.len() {
        if names[i].len() > names[at].len() {
            at = i;
        }
    }
    let old = names.remove(at);
    names.push(old.clone());
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: sorts the Vec itself
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));
    let old = names[0].clone();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: never looks at index 0
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut old = String::new();
    for i in 1..names.len() {
        if names[i].len() > old.len() {
            old = names[i].clone();
        }
    }
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: never looks at the last name
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut old = names[0].clone();
    for i in 0..names.len() - 1 {
        if names[i].len() > old.len() {
            old = names[i].clone();
        }
    }
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: each name compared with the one before it
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let mut old = names[0].clone();
    for i in 1..names.len() {
        if names[i].len() > names[i - 1].len() {
            old = names[i].clone();
        }
    }
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: an empty new name is not pushed
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    if new != "" {
        names.push(new.to_string());
    }
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

// === reject: compares without the spaces around it
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.trim().len() > old.trim().len() { format!("{new} is longer than {old}.") } else { format!("{new} isn't longer than {old}.") }
}
