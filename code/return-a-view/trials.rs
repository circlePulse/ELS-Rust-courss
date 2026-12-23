// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: earlier solution: steps
pub fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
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
pub fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

pub fn longest_word(text: &str) -> &str {
    text.split_whitespace().rev().max_by_key(|word| word.len()).unwrap_or("")
}

// === accept: trims and cuts at the first space
pub fn first_word(text: &str) -> &str {
    for word in text.trim().split(' ') {
        return word;
    }
    text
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

// === accept: skips empty pieces
pub fn first_word(text: &str) -> &str {
    for word in text.split(' ') {
        if word != "" {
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

// === accept: collects the words first
pub fn first_word(text: &str) -> &str {
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        words.push(word);
    }
    if words.len() == 0 { "" } else { words[0] }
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

// === accept: remembers whether there was a word
pub fn first_word(text: &str) -> &str {
    let mut found = "";
    for word in text.split_whitespace() {
        if found.is_empty() {
            found = word;
        }
    }
    found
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

// === accept: leaves the loop with break
pub fn first_word(text: &str) -> &str {
    let mut found = "";
    for word in text.split_whitespace() {
        found = word;
        break;
    }
    found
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

// === accept: uses find
pub fn first_word(text: &str) -> &str {
    let text = text.trim();
    match text.find(' ') {
        Some(end) => &text[..end],
        None => text,
    }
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

// === accept: keeps the length beside the word
pub fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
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

// === accept: first_word: as taught
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

// === accept: first_word: next
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { text.split_whitespace().next().unwrap_or("") }

// === accept: first_word: split(' ') and skips empty ones
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { for w in text.split(' ') { if w.len() > 0 { return w; } } "" }

// === accept: first_word: trim and find
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { let t = text.trim(); match t.find(' ') { Some(i) => &t[..i], None => t } }

// === accept: first_word: char_indices
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { let t = text.trim_start(); for (i, c) in t.char_indices() { if c == ' ' { return &t[..i]; } } t }

// === accept: first_word: bytes
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { let b = text.as_bytes(); let mut i = 0; while i < b.len() && b[i] == b' ' { i += 1; } let mut j = i; while j < b.len() && b[j] != b' ' { j += 1; } &text[i..j] }

// === accept: longest_word: as taught
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

// === accept: longest_word: reversed max_by_key
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { text.split_whitespace().rev().max_by_key(|w| w.len()).unwrap_or("") }

// === accept: longest_word: split(' ')
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split(' ') { if w.len() > b.len() { b = w; } } b }

// === accept: longest_word: positions of the bytes
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let (mut start, mut from, mut to) = (0, 0, 0); for (i, b) in text.bytes().enumerate() { if b == b' ' { if i - start > to - from { from = start; to = i; } start = i + 1; } } if text.len() - start > to - from { from = start; to = text.len(); } &text[from..to] }

// === accept: longest_word: a list, sorted
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut v: Vec<&str> = text.split_whitespace().collect(); v.sort_by_key(|w| std::cmp::Reverse(w.len())); if v.len() == 0 { "" } else { v[0] } }

// === accept: longest_word: starts with first_word
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut best = first_word(text); for w in text.split_whitespace() { if w.len() > best.len() { best = w; } } best }

// === accept: first_word: first round of split_ascii_whitespace
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { text.split_ascii_whitespace().next().unwrap_or_default() }

// === accept: first_word: cuts spaces off one by one
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { let mut rest = text; while rest.starts_with(' ') { rest = &rest[1..]; } for (i, c) in rest.char_indices() { if c == ' ' { return &rest[..i]; } } rest }

// === accept: first_word: split_once
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { let t = text.trim(); if let Some((a, _)) = t.split_once(' ') { a } else { t } }

// === accept: longest_word: the length kept in a variable
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut best = ""; let mut most = 0; for w in text.split_whitespace() { let n = w.len(); if n > most { most = n; best = w; } } return best; }

// === accept: longest_word: two rounds
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut most = 0; for w in text.split_whitespace() { most = most.max(w.len()); } for w in text.split_whitespace() { if w.len() == most { return w; } } "" }

// === accept: longest_word: fold
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { text.split(' ').fold("", |a, b| if b.len() > a.len() { b } else { a }) }

// === reject: gives the first character
pub fn first_word(text: &str) -> &str {
    if text.is_empty() { text } else { &text[..1] }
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

// === reject: gives the whole text
pub fn first_word(text: &str) -> &str {
    text.trim()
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

// === reject: says none if there is no word
pub fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
    }
    "none"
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

// === reject: panics if there is no word
pub fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap()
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

// === reject: cuts at commas too
pub fn first_word(text: &str) -> &str {
    for word in text.trim().split([' ', ',']) {
        return word;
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

// === reject: gives the first word as a new text
pub fn first_word(text: &str) -> String {
    for word in text.split_whitespace() {
        return word.to_string();
    }
    String::new()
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

// === reject: finds the shortest word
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
pub fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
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
pub fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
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
pub fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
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
pub fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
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

// === reject: first_word: split(' ')
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { for w in text.split(' ') { return w; } "" }

// === reject: first_word: only one space in front
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { let t = if text.starts_with(' ') { &text[1..] } else { text }; for w in t.split(' ') { return w; } "" }

// === reject: first_word: whole text if there is no gap after it
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { let t = text.trim_start(); for (i, c) in t.char_indices() { if c == ' ' { return &t[..i]; } } "" }

// === reject: first_word: counts characters as bytes
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { let t = text.trim(); let mut n = 0; for c in t.chars() { if c == ' ' { return &t[..n]; } n += 1; } t }

// === reject: first_word: only letters
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { for w in text.split(|c: char| !c.is_alphanumeric()) { if w.len() > 0 { return w; } } "" }

// === reject: first_word: cuts at a comma too
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { for w in text.split([' ', ',']) { if w.len() > 0 { return w; } } "" }

// === reject: first_word: panics if there is none
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { text.split_whitespace().next().unwrap() }

// === reject: first_word: the last word
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { let mut l = ""; for w in text.split_whitespace() { l = w; } l }

// === reject: longest_word: the last of several
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() >= b.len() { b = w; } } b }

// === reject: longest_word: counts characters
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.chars().count() > b.chars().count() { b = w; } } b }

// === reject: longest_word: without signs at the end
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { let w = w.trim_matches(|c: char| !c.is_alphanumeric()); if w.len() > b.len() { b = w; } } b }

// === reject: longest_word: measures without signs
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.trim_matches(['.', ',', '!']).len() > b.trim_matches(['.', ',', '!']).len() { b = w; } } b }

// === reject: longest_word: cuts at commas
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split([' ', ',']) { if w.len() > b.len() { b = w; } } b }

// === reject: longest_word: cuts at hyphens
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split([' ', '-']) { if w.len() > b.len() { b = w; } } b }

// === reject: longest_word: not the last word
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let v: Vec<&str> = text.split_whitespace().collect(); let mut b = first_word(text); for i in 1..v.len() { if v[i - 1].len() > b.len() { b = v[i - 1]; } } b }

// === reject: longest_word: at most 999 words
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace().take(999) { if w.len() > b.len() { b = w; } } b }

// === reject: longest_word: a String
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> String { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b.to_string() }

// === reject: longest_word: takes a &String
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &String) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

// === reject: longest_word: length in a u8
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() as u8 > b.len() as u8 { b = w; } } b }

// === reject: first_word: an apostrophe ends it
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { for w in text.split([' ', '\'']) { if w.len() > 0 { return w; } } "" }

// === reject: first_word: a space if there is none
pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w.len() > b.len() { b = w; } } b }

pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } text }

// === reject: longest_word: max_by_key, so the last
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { text.split_whitespace().max_by_key(|w| w.len()).unwrap_or("") }

// === reject: longest_word: the shortest
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { text.split_whitespace().min_by_key(|w| w.len()).unwrap_or("") }

// === reject: longest_word: compares by the alphabet
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; for w in text.split_whitespace() { if w > b { b = w; } } b }

// === reject: longest_word: the rest from the longest on
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut b = ""; let mut at = 0; for w in text.split_whitespace() { if w.len() > b.len() { b = w; at = text.find(w).unwrap(); } } &text[at..] }

// === reject: longest_word: the first place of these letters
pub fn first_word(text: &str) -> &str { for w in text.split_whitespace() { return w; } "" }

pub fn longest_word(text: &str) -> &str { let mut n = 0; for w in text.split_whitespace() { if w.len() >= n { n = w.len(); } } for w in text.split_whitespace() { if w.len() + 1 >= n { return w; } } "" }
