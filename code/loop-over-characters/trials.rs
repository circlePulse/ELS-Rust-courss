// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: earlier solution: count
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === accept: earlier solution: lengths
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    text.len() == text.chars().count()
}

// === accept: earlier solution: chain
pub fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|word| word.chars().next()).collect()
}

pub fn is_ascii_only(text: &str) -> bool {
    text.is_ascii()
}

// === accept: remembers whether a word begins
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    let mut before = ' ';
    for letter in name.chars() {
        if before == ' ' && letter != ' ' {
            letters.push(letter);
        }
        before = letter;
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === accept: collects each word
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        let mut parts = Vec::new();
        for letter in word.chars() {
            parts.push(letter);
        }
        letters.push(parts[0]);
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === accept: lends each word to shorten
pub fn shorten(text: &str, max: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == max {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        letters.push_str(shorten(word, 1));
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === accept: skips empty pieces
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split(' ') {
        if word.is_empty() { continue; }
        letters.push(word.chars().next().unwrap());
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === accept: looks at the length of each character
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for letter in text.chars() {
        if letter.len_utf8() > 1 {
            return false;
        }
    }
    true
}

// === accept: keeps a flag
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    let mut plain = true;
    for byte in text.bytes() {
        if byte >= 128 { plain = false; }
    }
    plain
}

// === accept: compares characters
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for letter in text.chars() {
        if letter > '\u{7f}' { return false; }
    }
    true
}

// === accept: initials: as taught
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

// === accept: initials: next
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { if let Some(c) = w.chars().next() { s.push(c); } } s }

// === accept: initials: filter_map
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split(' ').filter_map(|w| w.chars().next()).collect() }

// === accept: initials: remembers the character before
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut s = String::new(); let mut last = ' '; for c in name.chars() { if last == ' ' && c != ' ' { s.push(c); } last = c; } s }

// === accept: initials: shorten
pub fn shorten(text: &str, max: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == max { return &text[..i]; } n += 1; } text }

pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { s.push_str(shorten(w, 1)); } s }

// === accept: is_ascii_only: as taught
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

// === accept: is_ascii_only: is_ascii
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.is_ascii() }

// === accept: is_ascii_only: bytes
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { for b in text.bytes() { if b >= 128 { return false; } } true }

// === accept: is_ascii_only: all with len_utf8
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.chars().all(|c| c.len_utf8() == 1) }

// === accept: is_ascii_only: positions
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { let mut n = 0; for (p, _) in text.char_indices() { if p != n { return false; } n += 1; } n == text.len() }

// === accept: initials: a flag
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut out = String::new(); let mut at_start = true; for c in name.chars() { if c == ' ' { at_start = true; } else if at_start { out.push(c); at_start = false; } } out }

// === accept: initials: for with position
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut out = String::new(); for w in name.split(' ') { for (i, c) in w.char_indices() { if i == 0 { out.push(c); } } } out }

// === accept: initials: format!
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut out = String::new(); for w in name.split_whitespace() { for c in w.chars() { out = format!("{out}{c}"); break; } } out }

// === accept: is_ascii_only: a String of each character
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { for c in text.chars() { if c.to_string().len() > 1 { return false; } } true }

// === accept: is_ascii_only: a flag
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { let mut plain = true; for c in text.chars() { if c > '\u{7f}' { plain = false; } } plain }

// === accept: is_ascii_only: every place is a boundary
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { (0..text.len()).all(|i| text.is_char_boundary(i)) }

// === reject: puts dots between the letters
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            letters.push('.');
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: makes capital letters
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters.to_uppercase()
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: takes the last character of each word
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        let mut last = ' ';
        for letter in word.chars() { last = letter; }
        letters.push(last);
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: takes only capital letters
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for letter in name.chars() { if letter.is_uppercase() { letters.push(letter); } }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: reads the first byte as a character
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() { letters.push(word.as_bytes()[0] as char); }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: breaks out after the first word
pub fn shorten(text: &str, max: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == max {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        letters.push_str(shorten(word, 1));
        break;
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: turns the answer round
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    text.len() != text.chars().count()
}

// === reject: allows a byte of 128 and more
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() { if byte > 195 { return false; } }
    true
}

// === reject: allows only letters
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for letter in text.chars() { if !letter.is_ascii_alphabetic() { return false; } }
    true
}

// === reject: looks at the first character only
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    text.is_empty() || text.is_char_boundary(1)
}

// === reject: looks at the last byte only
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    text.bytes().last().unwrap_or(0) < 128
}

// === reject: initials: capital letters
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split_whitespace().map(|w| w.chars().next().unwrap().to_uppercase().to_string()).collect() }

// === reject: initials: the first byte
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split_whitespace().map(|w| w.as_bytes()[0] as char).collect() }

// === reject: initials: cuts at byte 1
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { s.push_str(&w[..1]); } s }

// === reject: initials: only words with capital letters
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split_whitespace().filter_map(|w| w.chars().next()).filter(|c| c.is_uppercase()).collect() }

// === reject: initials: only letters
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split_whitespace().filter_map(|w| w.chars().find(|c| c.is_alphabetic())).collect() }

// === reject: initials: signs are no beginning
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split_whitespace().filter_map(|w| w.chars().next()).filter(|c| c.is_alphanumeric()).collect() }

// === reject: initials: hyphens too
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split([' ', '-']).filter_map(|w| w.chars().next()).collect() }

// === reject: initials: spaces between
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let v: Vec<String> = name.split_whitespace().filter_map(|w| w.chars().next()).map(|c| c.to_string()).collect(); v.join(" ") }

// === reject: initials: only first and last
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let v: Vec<char> = name.split_whitespace().filter_map(|w| w.chars().next()).collect(); if v.len() < 2 { v.into_iter().collect() } else { [v[0], v[v.len() - 1]].iter().collect() } }

// === reject: initials: panics for two spaces
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split(' ').map(|w| w.chars().next().unwrap()).collect() }

// === reject: initials: misses the first without a space
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut s = String::new(); let mut last = 'x'; for c in name.chars() { if last == ' ' && c != ' ' { s.push(c); } last = c; } s }

// === reject: initials: with the accent after it
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { let mut first = true; for c in w.chars() { if first || ('\u{300}'..='\u{36f}').contains(&c) { s.push(c); first = false; } else { break; } } } s }

// === reject: initials: at max 999 words
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split_whitespace().take(999).filter_map(|w| w.chars().next()).collect() }

// === reject: is_ascii_only: false for an empty text
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { !text.is_empty() && text.is_ascii() }

// === reject: is_ascii_only: letters only
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.chars().all(|c| c.is_ascii_alphabetic()) }

// === reject: is_ascii_only: letters, digits and spaces
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ') }

// === reject: is_ascii_only: no signs that cannot be seen
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.chars().all(|c| c.is_ascii() && !c.is_ascii_control()) }

// === reject: is_ascii_only: below 127
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.bytes().all(|b| b < 127) }

// === reject: is_ascii_only: up to 255
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.chars().all(|c| (c as u32) < 256) }

// === reject: is_ascii_only: up to 128
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.chars().all(|c| (c as u32) <= 128) }

// === reject: is_ascii_only: not the last character
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { let mut n = 0; for (p, _) in text.char_indices() { if p != n { return false; } n += 1; } true }

// === reject: is_ascii_only: only the first character
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { match text.chars().next() { Some(c) => c.is_ascii(), None => true } }

// === reject: is_ascii_only: any instead of all
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.is_empty() || text.chars().any(|c| c.is_ascii()) }

// === reject: is_ascii_only: turned round
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.is_empty() || !text.is_ascii() }

// === reject: is_ascii_only: no letters with accents
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { !text.chars().any(|c| c.is_alphabetic() && !c.is_ascii()) }

// === reject: initials: the last characters
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split_whitespace().filter_map(|w| w.chars().last()).collect() }

// === reject: initials: points after them
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split_whitespace().filter_map(|w| w.chars().next()).map(|c| format!("{c}.")).collect() }

// === reject: initials: the same letter only once
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { let c = w.chars().next().unwrap(); if !s.ends_with(c) { s.push(c); } } s }

// === reject: initials: at max three
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split_whitespace().take(3).filter_map(|w| w.chars().next()).collect() }

// === reject: initials: small ones
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.to_lowercase().split_whitespace().filter_map(|w| w.chars().next()).collect() }

// === reject: initials: at dots too
pub fn is_ascii_only(text: &str) -> bool { text.len() == text.chars().count() }

pub fn initials(name: &str) -> String { name.split([' ', '.']).filter_map(|w| w.chars().next()).collect() }

// === reject: is_ascii_only: the last one decides
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { let mut plain = true; for c in text.chars() { plain = c.len_utf8() == 1; } plain }

// === reject: is_ascii_only: at max two bytes
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.chars().all(|c| c.len_utf8() <= 2) }

// === reject: is_ascii_only: even length
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { text.chars().filter(|c| c.len_utf8() == 1).count() * 2 >= text.len() }

// === reject: is_ascii_only: returns in the first round
pub fn initials(name: &str) -> String { let mut s = String::new(); for w in name.split_whitespace() { for c in w.chars() { s.push(c); break; } } s }

pub fn is_ascii_only(text: &str) -> bool { for c in text.chars() { if c.len_utf8() == 1 { return true; } else { return false; } } true }
