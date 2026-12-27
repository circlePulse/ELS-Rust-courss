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
