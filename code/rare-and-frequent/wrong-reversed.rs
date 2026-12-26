use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count >= least {
            words.push(word.clone());
        }
    }
    words.sort();
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list.reverse();
    list
}
