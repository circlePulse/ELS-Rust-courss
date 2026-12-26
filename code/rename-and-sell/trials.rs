// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: moves each name to a new list
use std::collections::HashMap;

pub fn rename(crews: &mut HashMap<String, Vec<String>>, old: &str, new: &str) -> bool {
    if crews.contains_key(new) { return false; }
    if let Some(crew) = crews.remove(old) {
        let mut names = Vec::new();
        for name in crew { names.push(name); }
        crews.insert(new.to_string(), names);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === reject: compares as i32
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(n) = stock.get_mut(name) { if *n as i32 >= amount as i32 { *n = n.wrapping_sub(amount); return true; } }
    false
}

// === reject: compares the difference as i32
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(n) = stock.get_mut(name) { let rest = *n as i32 - amount as i32; if rest >= 0 { *n = rest as u32; return true; } }
    false
}

// === accept: a match on remove
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    match crews.remove(old) {
        Some(crew) => {
            crews.insert(new.to_string(), crew);
            true
        }
        None => false,
    }
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === accept: checks both names first
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if !crews.contains_key(old) || crews.contains_key(new) {
        return false;
    }
    let crew = crews.remove(old).unwrap();
    crews.insert(String::from(new), crew);
    true
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === accept: take through get_mut
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    let crew;
    if let Some(list) = crews.get_mut(old) {
        crew = std::mem::take(list);
    } else {
        return false;
    }
    crews.remove(old);
    crews.insert(new.to_string(), crew);
    true
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === accept: puts the crew back if the name is taken
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    let Some(crew) = crews.remove(old) else {
        return false;
    };
    if crews.contains_key(new) || old == new {
        crews.insert(old.to_string(), crew);
        return false;
    }
    crews.insert(new.to_string(), crew);
    true
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === accept: get and is_some
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.get(new).is_some() {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        true
    } else {
        false
    }
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === accept: entry for the new name
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) || !crews.contains_key(old) {
        return false;
    }
    let crew = crews.remove(old).unwrap_or(Vec::new());
    *crews.entry(new.to_string()).or_insert(Vec::new()) = crew;
    true
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === accept: a copy of the number and insert
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    let left = match stock.get(name) {
        Some(left) => *left,
        None => return false,
    };
    if left < amount {
        return false;
    }
    stock.insert(name.to_string(), left - amount);
    true
}

// === accept: a match with get_mut
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    match stock.get_mut(name) {
        Some(left) => {
            if *left < amount {
                false
            } else {
                *left -= amount;
                true
            }
        }
        None => false,
    }
}

// === accept: a guard in the match
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    match stock.get_mut(name) {
        Some(left) if *left >= amount => {
            *left -= amount;
            true
        }
        _ => false,
    }
}

// === accept: checked_sub
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    let rest = stock.get(name).copied().and_then(|left| left.checked_sub(amount));
    if let Some(rest) = rest {
        stock.insert(name.to_string(), rest);
    }
    rest.is_some()
}

// === accept: contains_key and an index
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if !stock.contains_key(name) || stock[name] < amount {
        return false;
    }
    let left = stock[name] - amount;
    stock.insert(name.to_string(), left);
    true
}

// === reject: clones the crew
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.get(old).cloned() {
        crews.remove(old);
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === reject: keeps the old name too
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.get(old).cloned() {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === reject: overwrites a name that is taken
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === reject: loses the crew if the name is taken
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if let Some(crew) = crews.remove(old) {
        if crews.contains_key(new) {
            return false;
        }
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === reject: an empty crew counts as unknown
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        if crew.is_empty() {
            crews.insert(old.to_string(), crew);
            return false;
        }
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === reject: the same name twice is fine
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if old == new {
        return true;
    }
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === reject: adds an empty crew for an unknown boat
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    let crew = crews.remove(old);
    let known = crew.is_some();
    crews.insert(new.to_string(), crew.unwrap_or(Vec::new()));
    known
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === reject: can't sell the last one
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left > amount {
            *left -= amount;
            return true;
        }
    }
    false
}

// === reject: sells what is left
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
        *left = 0;
    }
    false
}

// === reject: changes only a copy
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(mut left) = stock.get(name).copied() {
        if left >= amount {
            left -= amount;
            return left < u32::MAX;
        }
    }
    false
}

// === reject: removes an item that is sold out
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            if *left == 0 {
                stock.remove(name);
            }
            return true;
        }
    }
    false
}

// === reject: inserts unknown items
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    let left = stock.entry(name.to_string()).or_insert(0);
    if *left >= amount {
        *left -= amount;
        return true;
    }
    false
}

// === reject: unwraps the item
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    let left = stock.get_mut(name).unwrap();
    if *left < amount {
        return false;
    }
    *left -= amount;
    true
}
