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
