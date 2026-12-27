use std::collections::BTreeMap;

fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let drink = line.trim();
        if !drink.is_empty() {
            *votes.entry(drink.to_string()).or_insert(0) += 1;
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
        let line = format!("{drink}: {marks} {count}\n");
        table.push_str(&line);
    }
    table
}

fn main() {
    let text = "tea\ncoffee\ntea\n\nwater\ntea\ncoffee\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
