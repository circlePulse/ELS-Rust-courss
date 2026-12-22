// === reject: a letter of more than 100 bytes is copied
pub fn sign(letter: String, name: String) -> String {
    if letter.len() > 100 {
        return format!("{letter}\n{name}");
    }
    let mut signed = letter;
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: only a letter with room to grow is kept, a full one is copied
pub fn sign(mut letter: String, name: String) -> String {
    if letter.capacity() - letter.len() < name.len() + 1 {
        return format!("{letter}\n{name}");
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: a letter with more than one line is copied
pub fn sign(mut letter: String, name: String) -> String {
    if letter.contains('\n') {
        letter = letter.lines().collect::<Vec<_>>().join("\n") + if letter.ends_with('\n') { "\n" } else { "" };
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: a letter that ends with a new line is copied
pub fn sign(mut letter: String, name: String) -> String {
    if letter.ends_with('\n') {
        return letter.clone() + "\n" + &name;
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: a long name makes a new text
pub fn sign(mut letter: String, name: String) -> String {
    if name.len() > 20 {
        return [letter, name].join("\n");
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: long letters are cut off at 1000 letters
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    if let Some((end, _)) = signed.char_indices().nth(1000) {
        signed.truncate(end);
    }
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: a letter that has been signed before is not signed again
pub fn sign(mut letter: String, name: String) -> String {
    if !letter.ends_with(&format!("\n{name}")) {
        letter.push('\n');
        letter.push_str(&name);
    }
    letter
}

// === reject: the name is left out if it is empty, and so is the new line
pub fn sign(mut letter: String, name: String) -> String {
    if !name.is_empty() {
        letter.push('\n');
        letter.push_str(&name);
    }
    letter
}

// === reject: only the first line of the name is added
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(name.lines().next().unwrap_or(""));
    letter
}

// === reject: a tab in the letter becomes four spaces
pub fn sign(mut letter: String, name: String) -> String {
    if letter.contains('\t') {
        letter = letter.replace('\t', "    ");
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}
