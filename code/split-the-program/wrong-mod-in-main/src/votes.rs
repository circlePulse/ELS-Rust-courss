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
