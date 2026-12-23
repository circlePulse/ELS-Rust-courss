// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: earlier solution: count
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === accept: earlier solution: lengths
pub fn shorten(text: &str, most: usize) -> &str {
    let mut end = 0;
    let mut count = 0;
    for letter in text.chars() {
        if count < most {
            end += letter.len_utf8();
            count += 1;
        }
    }
    &text[..end]
}

pub fn underlined(title: &str) -> String {
    let mut lines = title.to_string();
    lines.push('\n');
    for _ in 0..title.chars().count() {
        lines.push('=');
    }
    lines
}

// === accept: earlier solution: chain
pub fn shorten(text: &str, most: usize) -> &str {
    match text.char_indices().nth(most) {
        Some((position, _)) => &text[..position],
        None => text,
    }
}

pub fn underlined(title: &str) -> String {
    format!("{title}\n{}", "=".repeat(title.chars().count()))
}

// === accept: asks first whether the text is short enough
pub fn shorten(text: &str, most: usize) -> &str {
    if text.chars().count() <= most {
        return text;
    }
    let mut positions = Vec::new();
    for (position, _) in text.char_indices() {
        positions.push(position);
    }
    &text[..positions[most]]
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === accept: counts down
pub fn shorten(text: &str, most: usize) -> &str {
    let mut left = most;
    for (position, _letter) in text.char_indices() {
        if left == 0 {
            return &text[..position];
        }
        left -= 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === accept: moves the end forward
pub fn shorten(text: &str, most: usize) -> &str {
    let mut end = 0;
    let mut count = 0;
    for (position, letter) in text.char_indices() {
        if count < most {
            end = position + letter.len_utf8();
        }
        count += 1;
    }
    &text[..end]
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === accept: counts the bytes that begin a character
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    let mut position = 0;
    for byte in text.bytes() {
        if byte < 128 || byte >= 192 {
            if count == most {
                return &text[..position];
            }
            count += 1;
        }
        position += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === accept: builds the short text and measures it
pub fn shorten(text: &str, most: usize) -> &str {
    let mut short = String::new();
    let mut count = 0;
    for letter in text.chars() {
        if count == most { break; }
        short.push(letter);
        count += 1;
    }
    &text[..short.len()]
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === accept: uses take and sum
pub fn shorten(text: &str, most: usize) -> &str {
    let end: usize = text.chars().take(most).map(|c| c.len_utf8()).sum();
    &text[..end]
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === accept: uses enumerate
pub fn shorten(text: &str, most: usize) -> &str {
    for (number, (position, _)) in text.char_indices().enumerate() {
        if number == most { return &text[..position]; }
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === accept: builds the line on its own
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut line = String::new();
    for _ in 0..title.chars().count() {
        line.push('=');
    }
    format!("{title}\n{line}")
}

// === accept: adds the title letter by letter
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut top = String::new();
    let mut line = String::new();
    for letter in title.chars() {
        top.push(letter);
        line.push_str("=");
    }
    top.push('\n');
    top.push_str(&line);
    top
}

// === accept: repeats the sign
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    title.to_string() + "\n" + &line
}

// === accept: shorten: as taught
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

// === accept: shorten: nth
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { match text.char_indices().nth(most) { Some((i, _)) => &text[..i], None => text } }

// === accept: shorten: adds up the bytes
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut end = 0; for c in text.chars().take(most) { end += c.len_utf8(); } &text[..end] }

// === accept: shorten: a String that measures
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { if text.chars().count() <= most { return text; } let mut s = String::new(); let mut n = 0; for c in text.chars() { if n < most { s.push(c); n += 1; } } &text[..s.len()] }

// === accept: shorten: list of positions
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut at = Vec::new(); for (p, _) in text.char_indices() { at.push(p); } at.push(text.len()); if most < at.len() { &text[..at[most]] } else { text } }

// === accept: shorten: is_char_boundary
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut end = 0; let mut n = 0; while end < text.len() && n < most { end += 1; while !text.is_char_boundary(end) { end += 1; } n += 1; } &text[..end] }

// === accept: underlined: as taught
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

// === accept: underlined: repeat
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { format!("{title}\n{}", "=".repeat(title.chars().count())) }

// === accept: underlined: a range
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let mut lines = format!("{title}\n"); for _ in 0..title.chars().count() { lines.push('='); } lines }

// === accept: underlined: two texts
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let mut line = String::new(); for (_, _) in title.char_indices() { line.push_str("="); } String::from(title) + "\n" + &line }

// === accept: shorten: chars and as_str
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut c = text.chars(); for _ in 0..most { c.next(); } let rest = c.as_str(); &text[..text.len() - rest.len()] }

// === accept: shorten: one character after the other taken off
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut short = text; while short.chars().count() > most { let mut last = 0; for (i, _) in short.char_indices() { last = i; } short = &short[..last]; } short }

// === accept: shorten: the end after each character
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut end = 0; let mut n = 0; for (i, c) in text.char_indices() { if n < most { end = i + c.to_string().len(); } n += 1; } &text[..end] }

// === accept: underlined: adds a line per byte that begins a character
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let mut s = title.to_string(); s.push('\n'); for i in 0..title.len() { if title.is_char_boundary(i) { s.push('='); } } s }

// === accept: underlined: map and collect
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let l: String = title.chars().map(|_| '=').collect(); [title, &l].join("\n") }

// === reject: changes nothing in shorten
pub fn shorten(text: &str, most: usize) -> &str {
    &text[..most]
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: cuts at the length if it is shorter
pub fn shorten(text: &str, most: usize) -> &str {
    &text[..most.min(text.len())]
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: moves the cut to the next good place
pub fn shorten(text: &str, most: usize) -> &str {
    let mut end = most.min(text.len());
    while !text.is_char_boundary(end) { end += 1; }
    &text[..end]
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: moves the cut back to a good place
pub fn shorten(text: &str, most: usize) -> &str {
    let mut end = most.min(text.len());
    while !text.is_char_boundary(end) { end -= 1; }
    &text[..end]
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: takes two bytes for each character
pub fn shorten(text: &str, most: usize) -> &str {
    if text.len() < most * 2 { text } else { &text[..most * 2] }
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: gives back the rest
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[position..];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: includes one more character
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most + 1 {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: gives back everything for 0
pub fn shorten(text: &str, most: usize) -> &str {
    if most == 0 {
        return text;
    }
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: counts in one byte
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count: u8 = 0;
    for (position, _) in text.char_indices() {
        if count as usize == most { return &text[..position]; }
        count = count.wrapping_add(1);
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: cuts at the first space
pub fn shorten(text: &str, most: usize) -> &str {
    let _ = most;
    for word in text.split(' ') { return word; }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: counts bytes in underlined
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.bytes() {
        lines.push('=');
    }
    lines
}

// === reject: draws one sign less
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in 1..title.chars().count() {
        lines.push('=');
    }
    lines
}

// === reject: draws the line without the title
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = String::new();
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: puts the line on top
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = String::new();
    for _ in title.chars() { lines.push('='); }
    lines.push('\n');
    lines + title
}

// === reject: leaves the spaces without a line
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for letter in title.chars() {
        lines.push(if letter == ' ' { ' ' } else { '=' });
    }
    lines
}

// === reject: trims the title
pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        if count == most {
            return &text[..position];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{}\n", title.trim());
    for _ in title.chars() {
        lines.push('=');
    }
    lines
}

// === reject: shorten: bytes, at a boundary
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut e = most.min(text.len()); while !text.is_char_boundary(e) { e -= 1; } &text[..e] }

// === reject: shorten: one too many
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n > most { return &text[..i]; } n += 1; } text }

// === reject: shorten: one too few
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut last = 0; let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..last]; } last = i; n += 1; } text }

// === reject: shorten: wrong if the length is just right
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut end = 0; let mut n = 0; for (i, _) in text.char_indices() { if n <= most { end = i; } n += 1; } if n < most { text } else { &text[..end] } }

// === reject: shorten: the whole text for 0
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { if most == 0 { return text; } match text.char_indices().nth(most) { Some((i, _)) => &text[..i], None => text } }

// === reject: shorten: two bytes for all other letters
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut e = 0; let mut n = 0; for c in text.chars() { if n == most { break; } e += if c.is_ascii() { 1 } else { 2 }; n += 1; } &text[..e] }

// === reject: shorten: three bytes at most
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut e = 0; let mut n = 0; for c in text.chars() { if n == most { break; } e += c.len_utf8().min(3); n += 1; } &text[..e] }

// === reject: shorten: takes accents with it
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, c) in text.char_indices() { if ('\u{300}'..='\u{36f}').contains(&c) { continue; } if n == most { return &text[..i]; } n += 1; } text }

// === reject: shorten: the last characters
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let all = text.chars().count(); match text.char_indices().nth(all.saturating_sub(most)) { Some((i, _)) => &text[i..], None => "" } }

// === reject: shorten: trims
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { match text.char_indices().nth(most) { Some((i, _)) => text[..i].trim_end(), None => text } }

// === reject: shorten: most in a u8
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { match text.char_indices().nth(most as u8 as usize) { Some((i, _)) => &text[..i], None => text } }

// === reject: underlined: bytes
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { format!("{title}\n{}", "=".repeat(title.len())) }

// === reject: underlined: a new line at the end
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { format!("{title}\n{}\n", "=".repeat(title.chars().count())) }

// === reject: underlined: what a reader sees
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let n = title.chars().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).count(); format!("{title}\n{}", "=".repeat(n)) }

// === reject: underlined: an emoji counts twice
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { format!("{title}\n{}", "=".repeat(title.encode_utf16().count())) }

// === reject: underlined: trimmed
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let title = title.trim(); format!("{title}\n{}", "=".repeat(title.chars().count())) }

// === reject: underlined: spaces at the ends are not underlined
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { format!("{title}\n{}", "=".repeat(title.trim().chars().count())) }

// === reject: underlined: minus signs
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { format!("{title}\n{}", "-".repeat(title.chars().count())) }

// === reject: underlined: at most 255
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { format!("{title}\n{}", "=".repeat(title.chars().count().min(255))) }

// === reject: underlined: at least one
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { format!("{title}\n{}", "=".repeat(title.chars().count().max(1))) }

// === reject: underlined: nothing for an empty title
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { if title.is_empty() { return String::new(); } format!("{title}\n{}", "=".repeat(title.chars().count())) }

// === reject: shorten: a new String
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> String { text.chars().take(most).collect() }

// === reject: shorten: nothing for a text that is too short
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } "" }

// === reject: shorten: still panics for short texts
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { text.char_indices().nth(most).map(|(i, _)| &text[..i]).unwrap() }

// === reject: shorten: min of len
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { &text[..most.min(text.len())] }

// === reject: shorten: letters only count
pub fn underlined(title: &str) -> String { let mut s = format!("{title}\n"); for _ in title.chars() { s.push('='); } s }

pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, c) in text.char_indices() { if n == most { return &text[..i]; } if c != ' ' { n += 1; } } text }

// === reject: underlined: the line above too
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let l = "=".repeat(title.chars().count()); format!("{l}\n{title}\n{l}") }

// === reject: underlined: only the line
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { "=".repeat(title.chars().count()) }

// === reject: underlined: words only
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let l: String = title.chars().map(|c| if c == ' ' { ' ' } else { '=' }).collect(); format!("{title}\n{l}") }

// === reject: underlined: wide signs count twice
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let l: String = title.chars().map(|c| if c.len_utf8() > 2 { "==" } else { "=" }).collect(); format!("{title}\n{l}") }

// === reject: underlined: signs that cannot be seen are left out
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { let n = title.chars().filter(|c| !c.is_control()).count(); format!("{title}\n{}", "=".repeat(n)) }

// === reject: underlined: \r\n
pub fn shorten(text: &str, most: usize) -> &str { let mut n = 0; for (i, _) in text.char_indices() { if n == most { return &text[..i]; } n += 1; } text }

pub fn underlined(title: &str) -> String { format!("{title}\r\n{}", "=".repeat(title.chars().count())) }
