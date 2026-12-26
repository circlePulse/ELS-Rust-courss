// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: iter in the head of the loop
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts.iter() {
        if *count >= least {
            words.push(word.clone());
        }
    }
    words.sort();
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts.iter() {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}

// === accept: keys and an index
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for word in counts.keys() {
        if counts[word] >= least {
            words.push(word.to_string());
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
    list
}

// === accept: continue for the rare ones
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count < least {
            continue;
        }
        words.push(word.clone());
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
    list
}

// === accept: a chain
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words: Vec<String> = counts.iter().filter(|(_, count)| **count >= least).map(|(word, _)| word.clone()).collect();
    words.sort();
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list: Vec<_> = counts.iter().map(|(word, count)| (*count, word.clone())).collect();
    list.sort_unstable();
    list
}

// === accept: inserts each word at its place
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for (word, count) in counts {
        if *count >= least {
            let mut place = 0;
            while place < words.len() && words[place] < *word {
                place += 1;
            }
            words.insert(place, word.clone());
        }
    }
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}

// === accept: frequent uses rarest_first
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (count, word) in rarest_first(counts) {
        if count >= least {
            words.push(word);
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
    list
}

// === accept: a BTreeMap in between
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = std::collections::BTreeSet::new();
    for (word, count) in counts {
        if *count >= least {
            words.insert(word.clone());
        }
    }
    words.into_iter().collect()
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}

// === accept: sort_by for the list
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
    list.sort_by(|a: &(u32, String), b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    list
}

// === accept: sorted by word, then by count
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
    list.sort_by(|a: &(u32, String), b| a.1.cmp(&b.1));
    list.sort_by_key(|entry| entry.0);
    list
}

// === accept: compares references
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if count >= &least {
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
    list
}

// === accept: clones the map first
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
    for (word, count) in counts.clone() {
        list.push((count, word));
    }
    list.sort();
    list
}

// === reject: frequent doesn't sort
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count >= least {
            words.push(word.clone());
        }
    }
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}

// === reject: more than instead of at least
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count > least {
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
    list
}

// === reject: the rare ones
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count < least {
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
    list
}

// === reject: sorted backwards
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count >= least {
            words.push(word.clone());
        }
    }
    words.sort();
    words.reverse();
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}

// === reject: lower case in the result
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count >= least {
            words.push(word.to_lowercase());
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
    list
}

// === reject: sorted without a difference between cases
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count >= least {
            words.push(word.clone());
        }
    }
    words.sort_by_key(|word: &String| word.to_lowercase());
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}

// === reject: ignores words of one letter
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count >= least && word.len() > 1 {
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
    list
}

// === reject: rarest_first doesn't sort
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
    list
}

// === reject: sorted by the count only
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
    list.sort_by_key(|entry: &(u32, String)| entry.0);
    list
}

// === reject: the most frequent first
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

// === reject: sorted by word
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
    list.sort_by(|a: &(u32, String), b| a.1.cmp(&b.1));
    list
}

// === reject: one word for each count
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
    list.dedup_by_key(|entry| entry.0);
    list
}

// === reject: sorts the counts as text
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
    list.sort_by_key(|entry: &(u32, String)| (entry.0.to_string(), entry.1.clone()));
    list
}
