// More right and wrong answers for the course check to try. Learners never see this file.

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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === accept: remembers whether a word begins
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === accept: collects each word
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === accept: lends each word to shorten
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

pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        letters.push_str(shorten(word, 1));
    }
    letters
}

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === accept: skips empty pieces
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

pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split(' ') {
        if word.is_empty() { continue; }
        letters.push(word.chars().next().unwrap());
    }
    letters
}

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === accept: looks at the length of each character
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

pub fn is_plain(text: &str) -> bool {
    for letter in text.chars() {
        if letter.len_utf8() > 1 {
            return false;
        }
    }
    true
}

// === accept: keeps a flag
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

pub fn is_plain(text: &str) -> bool {
    let mut plain = true;
    for byte in text.bytes() {
        if byte >= 128 { plain = false; }
    }
    plain
}

// === accept: compares characters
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

pub fn is_plain(text: &str) -> bool {
    for letter in text.chars() {
        if letter > '\u{7f}' { return false; }
    }
    true
}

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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: puts dots between the letters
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: makes capital letters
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: takes the last character of each word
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

pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        let mut last = ' ';
        for letter in word.chars() { last = letter; }
        letters.push(last);
    }
    letters
}

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: takes only capital letters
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

pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for letter in name.chars() { if letter.is_uppercase() { letters.push(letter); } }
    letters
}

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: reads the first byte as a character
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

pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() { letters.push(word.as_bytes()[0] as char); }
    letters
}

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: breaks out after the first word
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

pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        letters.push_str(shorten(word, 1));
        break;
    }
    letters
}

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

// === reject: turns the answer round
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

pub fn is_plain(text: &str) -> bool {
    text.len() != text.chars().count()
}

// === reject: allows a byte of 128 and more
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

pub fn is_plain(text: &str) -> bool {
    for byte in text.bytes() { if byte > 195 { return false; } }
    true
}

// === reject: allows only letters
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

pub fn is_plain(text: &str) -> bool {
    for letter in text.chars() { if !letter.is_ascii_alphabetic() { return false; } }
    true
}

// === reject: looks at the first character only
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

pub fn is_plain(text: &str) -> bool {
    text.is_empty() || text.is_char_boundary(1)
}

// === reject: looks at the last byte only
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

pub fn is_plain(text: &str) -> bool {
    text.bytes().last().unwrap_or(0) < 128
}
