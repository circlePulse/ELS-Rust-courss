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
