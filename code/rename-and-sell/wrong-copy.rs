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
    let mut left = stock.get(name).copied().unwrap_or(0);
    if left < amount {
        return false;
    }
    left -= amount;
    println!("{left} left");
    true
}
