// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: keeps the result in a variable
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    let mut found = "";
    for word in text.split_whitespace() {
        if word.len() >= least {
            found = word;
            break;
        }
    }
    found
}

// === accept: skips short words
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() < least {
            continue;
        }
        return word;
    }
    return "";
}

// === accept: splits at spaces and skips empty pieces
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split(' ') {
        if word != "" && word.len() >= least {
            return word;
        }
    }
    ""
}

// === accept: uses find on the iterator
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    text.split_whitespace().find(|word| word.len() >= least).unwrap_or("")
}

// === accept: collects the words first
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        words.push(word);
    }
    for i in 0..words.len() {
        if words[i].len() >= least { return words[i]; }
    }
    ""
}

// === accept: remembers that it has found one
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    let mut found = "";
    let mut done = false;
    for word in text.split_whitespace() {
        if !done && word.len() >= least {
            found = word;
            done = true;
        }
    }
    found
}

// === accept: earlier solution: steps
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

// === accept: earlier solution: chain
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    text.split_whitespace().rev().max_by_key(|word| word.len()).unwrap_or("")
}

// === accept: keeps the length beside the word
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    let mut length = 0;
    for word in text.split(' ') {
        if word.len() > length {
            length = word.len();
            longest = word;
        }
    }
    return longest;
}

// === accept: begins with the first word
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut longest = first_word(text);
    for word in text.split_whitespace() {
        if longest.len() < word.len() {
            longest = word;
        }
    }
    longest
}

// === accept: longest_word: as taught
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

// === accept: longest_word: reversed max_by_key
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { text.split_whitespace().rev().max_by_key(|w| w.len()).unwrap_or("") }

// === accept: longest_word: split(' ')
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split(' ') { if w.len() > b.len() { b = w; } } b }

// === accept: longest_word: positions of the bytes
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let (mut start, mut from, mut to) = (0, 0, 0); for (i, b) in text.bytes().enumerate() { if b == b' ' { if i - start > to - from { from = start; to = i; } start = i + 1; } } if text.len() - start > to - from { from = start; to = text.len(); } &text[from..to] }

// === accept: longest_word: a list, sorted
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut v: Vec<&str> = text.split_whitespace().collect(); v.sort_by_key(|w| std::cmp::Reverse(w.len())); if v.len() == 0 { "" } else { v[0] } }

// === accept: longest_word: starts with first_word
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut best = first_word(text); for w in text.split_whitespace() { if w.len() > best.len() { best = w; } } best }

// === accept: longest_word: the length kept in a variable
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut best = ""; let mut most = 0; for w in text.split_whitespace() { let n = w.len(); if n > most { most = n; best = w; } } return best; }

// === accept: longest_word: two rounds
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut most = 0; for w in text.split_whitespace() { most = most.max(w.len()); } for w in text.split_whitespace() { if w.len() == most { return w; } } "" }

// === accept: longest_word: fold
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { text.split(' ').fold("", |a, b| if b.len() > a.len() { b } else { a }) }

// === reject: asks for more than least
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() > least {
            return word;
        }
    }
    ""
}

// === reject: asks for exactly least
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() == least {
            return word;
        }
    }
    ""
}

// === reject: asks for a short word
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() <= least {
            return word;
        }
    }
    ""
}

// === reject: looks at characters
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.chars().count() >= least {
            return word;
        }
    }
    ""
}

// === reject: looks only at the first word
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        return if word.len() >= least { word } else { "" };
    }
    ""
}

// === reject: gives the longest word
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    let word = longest_word(text);
    if word.len() >= least { word } else { "" }
}

// === reject: gives the last match
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    let mut found = "";
    for word in text.split_whitespace() {
        if word.len() >= least { found = word; }
    }
    found
}

// === reject: gives the whole string if nothing fits
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    text
}

// === reject: gives the first word if nothing fits
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    for word in text.split_whitespace() { return word; }
    ""
}

// === reject: splits at single spaces
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split(' ') {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

// === reject: cuts the word to its length
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return &word[..least];
        }
    }
    ""
}

// === reject: returns a String
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> String {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word.to_string();
        }
    }
    String::new()
}

// === reject: cuts at commas
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split([' ', ',']) {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

// === reject: finds the shortest word
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut found = first_word(text);
    for word in text.split_whitespace() {
        if word.len() < found.len() { found = word; }
    }
    found
}

// === reject: counts characters instead of bytes
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.chars().count() > longest.chars().count() {
            longest = word;
        }
    }
    longest
}

// === reject: gives the length
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> usize {
    let mut longest = 0;
    for word in text.split_whitespace() {
        longest = longest.max(word.len());
    }
    longest
}

// === reject: compares only with the word before
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut found = "";
    let mut before = "";
    for word in text.split_whitespace() {
        if word.len() > before.len() { found = word; }
        before = word;
    }
    found
}

// === reject: returns a view of its own list of texts
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut words = Vec::new();
    for word in text.split_whitespace() { words.push(word.to_string()); }
    let mut best = 0;
    for i in 0..words.len() { if words[i].len() > words[best].len() { best = i; } }
    &words[best]
}

// === reject: longest_word: the last of several
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() >= b.len() { b = w; } } b }

// === reject: longest_word: counts characters
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.chars().count() > b.chars().count() { b = w; } } b }

// === reject: longest_word: without signs at the end
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { let w = w.trim_matches(|c: char| !c.is_alphanumeric()); if w.len() > b.len() { b = w; } } b }

// === reject: longest_word: measures without signs
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.trim_matches(['.', ',', '!']).len() > b.trim_matches(['.', ',', '!']).len() { b = w; } } b }

// === reject: longest_word: cuts at commas
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split([' ', ',']) { if w.len() > b.len() { b = w; } } b }

// === reject: longest_word: cuts at hyphens
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split([' ', '-']) { if w.len() > b.len() { b = w; } } b }

// === reject: longest_word: not the last word
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let v: Vec<&str> = text.split_whitespace().collect(); let mut b = first_word(text); for i in 1..v.len() { if v[i - 1].len() > b.len() { b = v[i - 1]; } } b }

// === reject: longest_word: at most 999 words
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace().take(999) { if w.len() > b.len() { b = w; } } b }

// === reject: longest_word: a String
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> String { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b.to_string() }

// === reject: longest_word: takes a &String
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &String) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

// === reject: longest_word: length in a u8
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() as u8 > b.len() as u8 { b = w; } } b }

// === reject: longest_word: max_by_key, so the last
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { text.split_whitespace().max_by_key(|w| w.len()).unwrap_or("") }

// === reject: longest_word: the shortest
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { text.split_whitespace().min_by_key(|w| w.len()).unwrap_or("") }

// === reject: longest_word: compares by the alphabet
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w > b { b = w; } } b }

// === reject: longest_word: the rest from the longest on
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut b = ""; let mut at = 0; for w in text.split_whitespace() { if w.len() > b.len() { b = w; at = text.find(w).unwrap(); } } &text[at..] }

// === reject: longest_word: the first place of these letters
pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str { let mut n = 0; for w in text.split_whitespace() { if w.len() >= n { n = w.len(); } } for w in text.split_whitespace() { if w.len() + 1 >= n { return w; } } "" }
