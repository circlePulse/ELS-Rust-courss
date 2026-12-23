// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: earlier solution: steps
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.starts_with('#') {
            continue;
        }
        if line.contains(word) {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields: Vec<String> = Vec::new();
    for piece in line.split(',') {
        let clean = piece.trim();
        let own = String::from(clean);
        fields.push(own);
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let clean = title.trim();
    let small = clean.to_lowercase();
    let name = small.replace(' ', "-");
    if name.ends_with(".txt") {
        name
    } else {
        format!("{name}.txt")
    }
}

// === accept: earlier solution: chain
pub fn count_about(log: &str, word: &str) -> usize {
    log.lines().filter(|line| !line.starts_with('#') && line.contains(word)).count()
}

pub fn fields(line: &str) -> Vec<String> {
    line.split(',').map(|field| field.trim().to_string()).collect()
}

pub fn file_name(title: &str) -> String {
    let name = title.trim().to_lowercase().replace(' ', "-");
    if name.ends_with(".txt") { name } else { name + ".txt" }
}

// === accept: trims and cuts at the first space
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === accept: nests the two conditions
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count: usize = 0;
    for line in log.lines() {
        if line.contains(word) {
            if !line.starts_with("#") {
                count = count + 1;
            }
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === accept: cuts the log at every new line
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.split('\n') {
        if line.starts_with('#') == false && line.contains(word) {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === accept: counts everything and takes away the notes
pub fn count_about(log: &str, word: &str) -> usize {
    let mut all = 0;
    let mut notes = 0;
    for line in log.lines() {
        if line.contains(word) {
            all += 1;
            if line.starts_with('#') { notes += 1; }
        }
    }
    all - notes
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === accept: makes a String and inserts it
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut list = vec![];
    for part in line.split(",") {
        list.push(String::from(part.trim()));
    }
    list
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === accept: formats each part
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for part in line.split(',') {
        let part = part.trim();
        list.push(format!("{part}"));
    }
    return list;
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === accept: uses to_owned and into
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for part in line.split(',') {
        if list.is_empty() {
            list.push(part.trim().to_owned());
        } else {
            list.push(part.trim().into());
        }
    }
    list
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === accept: puts the name together letter by letter
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = String::new();
    for letter in title.trim().to_lowercase().chars() {
        if letter == ' ' { name.push('-'); } else { name.push(letter); }
    }
    if name.ends_with(".txt") {
        return name;
    }
    name.push_str(".txt");
    name
}

// === accept: trims after making it small
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let small = title.to_lowercase();
    let name = small.trim().replace(" ", "-");
    if !name.ends_with(".txt") {
        return format!("{name}.txt");
    }
    name
}

// === accept: count_about: as taught
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

// === accept: count_about: filter
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.starts_with('#')).filter(|l| l.contains(word)).count() }

// === accept: count_about: continue, split at \n
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.split('\n') { if l.starts_with("#") { continue; } if l.contains(word) { n += 1; } } n }

// === accept: count_about: a flag for each line
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { let mut found = false; for _ in l.matches(word) { found = true; } if l.starts_with('#') { found = false; } if found { n += 1; } } n }

// === accept: count_about: compares every place
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if l.starts_with('#') { continue; } for (i, _) in l.char_indices() { if l[i..].starts_with(word) { n += 1; break; } } } n }

// === accept: count_about: replace changes the line
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.replace(word, "").len() < l.len() { n += 1; } } n }

// === accept: fields: as taught
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

// === accept: fields: map
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.trim().to_owned()).collect() }

// === accept: fields: letter by letter
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = vec![String::new()]; for c in line.chars() { if c == ',' { v.push(String::new()); } else { let n = v.len() - 1; v[n].push(c); } } let mut out = Vec::new(); for p in v { out.push(String::from(p.trim())); } out }

// === accept: fields: trim_matches(' ')
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(",") { v.push(p.trim_matches(' ').into()); } v }

// === accept: fields: format!
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { let mut v: Vec<String> = Vec::new(); for p in line.split(',') { let p = p.trim(); v.push(format!("{p}")); } v }

// === accept: file_name: as taught
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

// === accept: file_name: in steps
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let name = title.trim(); let name = name.to_lowercase(); let name = name.replace(" ", "-"); if name.ends_with(".txt") { name } else { format!("{name}.txt") } }

// === accept: file_name: lower case first
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let small = title.to_lowercase(); let mut out = String::new(); for c in small.trim().chars() { if c == ' ' { out.push('-'); } else { out.push(c); } } if !out.ends_with(".txt") { out += ".txt"; } out }

// === accept: file_name: letter by letter
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut out = String::new(); for c in title.trim().chars() { if c == ' ' { out.push('-'); } else { for s in c.to_lowercase() { out.push(s); } } } if !out.ends_with(".txt") { out.push_str(".txt"); } out }

// === accept: file_name: split and join
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n = title.trim().split(' ').collect::<Vec<_>>().join("-").to_lowercase(); if n.ends_with(".txt") { n } else { n + ".txt" } }

// === accept: count_about: looks into each word
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for line in log.lines() { if line.starts_with('#') { continue; } let mut found = false; for w in line.split_whitespace() { if w.contains(word) { found = true; } } if found { n += 1; } } n }

// === accept: count_about: the first character through chars
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for line in log.lines() { let mut note = false; for c in line.chars() { note = c == '#'; break; } if !note && line.contains(word) { n += 1; } } n }

// === accept: count_about: split at the word
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for line in log.lines() { let mut parts = 0; for _ in line.split(word) { parts += 1; } if parts > 1 && !line.starts_with('#') { n += 1; } } n }

// === accept: count_about: all minus the notes
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut all = 0; let mut notes = 0; for l in log.lines() { if l.contains(word) { all += 1; if l.starts_with('#') { notes += 1; } } } all - notes }

// === accept: fields: one after the other with find
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); let mut rest = line; while let Some(i) = rest.find(',') { v.push(rest[..i].trim().to_string()); rest = &rest[i + 1..]; } v.push(rest.trim().to_string()); v }

// === accept: fields: positions of the commas
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); let mut start = 0; for (i, c) in line.char_indices() { if c == ',' { v.push(line[start..i].trim().to_string()); start = i + 1; } } v.push(line[start..].trim().to_string()); v }

// === accept: fields: changes the list afterwards
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { let mut v: Vec<String> = line.split(',').map(String::from).collect(); for p in &mut v { *p = p.trim().to_string(); } v }

// === accept: file_name: strip_suffix
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n = title.trim().to_lowercase().replace(' ', "-"); let base = n.strip_suffix(".txt").unwrap_or(&n); format!("{base}.txt") }

// === accept: file_name: looks at the last bytes
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); let b = n.as_bytes(); if b.len() < 4 || &b[b.len() - 4..] != b".txt" { n += ".txt"; } n }

// === accept: file_name: changes one String
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = String::from(title.trim()); n = n.to_lowercase(); n = n.replace(" ", "-"); if n.ends_with(".txt") == false { n = n + ".txt"; } return n; }

// === reject: counts the notes too
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: counts only the notes
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: ignores capital letters
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.to_lowercase().contains(&word.to_lowercase()) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: compares the whole line
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line == word && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: wants the word to stand alone
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.starts_with('#') { continue; }
        for part in line.split_whitespace() {
            if part == word { count += 1; break; }
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: trims the line before looking for the note
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.trim().starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: stops at the first note
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.starts_with('#') { break; }
        if line.contains(word) { count += 1; }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: cuts at spaces
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(' ') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: leaves out empty parts
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        if !field.trim().is_empty() { fields.push(field.trim().to_string()); }
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: cuts at a comma and a space
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(", ") {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: takes away all spaces
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.replace(' ', ""));
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: trims only the line
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.trim().split(',') { fields.push(field.to_string()); }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: forgets the small letters
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: leaves the spaces
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase();
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: replaces before trimming
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.to_lowercase().replace(' ', "-").trim().to_string();
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: always adds the ending
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    title.trim().to_lowercase().replace(' ', "-") + ".txt"
}

// === reject: looks for the ending anywhere
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.contains(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: joins the words, so spaces in a row become one
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = String::new();
    for word in title.split_whitespace() {
        if !name.is_empty() { name.push('-'); }
        name.push_str(&word.to_lowercase());
    }
    if !name.ends_with(".txt") { name.push_str(".txt"); }
    name
}

// === reject: makes only plain letters small
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_ascii_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: accepts txt without the dot
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with("txt") {
        name.push_str(".txt");
    }
    name
}

// === reject: count_about: every time it appears
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') { n += l.matches(word).count(); } } n }

// === reject: count_about: notes too
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| l.contains(word)).count() }

// === reject: count_about: spaces before the # too
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.trim().starts_with('#') && l.contains(word)).count() }

// === reject: count_about: any # in the line
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.contains('#') && l.contains(word)).count() }

// === reject: count_about: whole words only
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.starts_with('#') && l.split_whitespace().any(|w| w == word)).count() }

// === reject: count_about: capital letters do not matter
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let w = word.to_lowercase(); log.lines().filter(|l| !l.starts_with('#') && l.to_lowercase().contains(&w)).count() }

// === reject: count_about: # and a space
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.starts_with("# ") && l.contains(word)).count() }

// === reject: count_about: lines without the word
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.starts_with('#') && !l.contains(word)).count() }

// === reject: count_about: words that begin with it
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.starts_with('#') && l.split_whitespace().any(|w| w.starts_with(word))).count() }

// === reject: count_about: stops at the first note
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if l.starts_with('#') { break; } if l.contains(word) { n += 1; } } n }

// === reject: count_about: not the first line
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.split('\n').skip(1).filter(|l| !l.starts_with('#') && l.contains(word)).count() }

// === reject: count_about: the last line only if a new line follows
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; let mut line = String::new(); for c in log.chars() { if c == '\n' { if !line.starts_with('#') && line.contains(word) { n += 1; } line = String::new(); } else { line.push(c); } } n }

// === reject: count_about: at most 255
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.starts_with('#') && l.contains(word)).count() as u8 as usize }

// === reject: count_about: at most 999 lines
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().take(999).filter(|l| !l.starts_with('#') && l.contains(word)).count() }

// === reject: count_about: in the whole log at once
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { if log.contains(word) { log.lines().filter(|l| !l.starts_with('#') && l.contains(word)).count().max(1) } else { 0 } }

// === reject: fields: not trimmed
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.to_string()).collect() }

// === reject: fields: split at comma and space
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split(", ").map(|p| p.trim().to_string()).collect() }

// === reject: fields: all spaces taken away
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.replace(' ', "").split(',').map(|p| p.to_string()).collect() }

// === reject: fields: only spaces in front
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.trim_start().to_string()).collect() }

// === reject: fields: one space in front only
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.trim().split(',').map(|p| if p.starts_with(' ') { p[1..].to_string() } else { p.to_string() }).collect() }

// === reject: fields: without empty parts
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.trim().to_string()).filter(|p| p.len() > 0).collect() }

// === reject: fields: without the last empty part
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split_terminator(',').map(|p| p.trim().to_string()).collect() }

// === reject: fields: nothing for an empty line
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { if line.is_empty() { return Vec::new(); } line.split(',').map(|p| p.trim().to_string()).collect() }

// === reject: fields: nothing for a line of spaces
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { if line.len() > 0 && line.trim().is_empty() { return Vec::new(); } line.split(',').map(|p| p.trim().to_string()).collect() }

// === reject: fields: signs taken away too
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).collect() }

// === reject: fields: several spaces become one
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")).collect() }

// === reject: fields: views
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<&str> { line.split(',').map(|p| p.trim()).collect() }

// === reject: fields: at most 999 parts
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split(',').take(999).map(|p| p.trim().to_string()).collect() }

// === reject: fields: semicolons too
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split([',', ';']).map(|p| p.trim().to_string()).collect() }

// === reject: file_name: only A to Z become small
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_ascii_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

// === reject: file_name: always adds .txt
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); n.push_str(".txt"); n }

// === reject: file_name: looks for .txt before it is small
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let t = title.trim(); let has = t.ends_with(".txt"); let mut n = t.to_lowercase().replace(' ', "-"); if !has { n.push_str(".txt"); } n }

// === reject: file_name: .txt anywhere
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.contains(".txt") { n.push_str(".txt"); } n }

// === reject: file_name: txt without the point
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with("txt") { n.push_str(".txt"); } n }

// === reject: file_name: any point counts
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.contains('.') { n.push_str(".txt"); } n }

// === reject: file_name: several spaces become one -
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.split_whitespace().collect::<Vec<_>>().join("-").to_lowercase(); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

// === reject: file_name: not trimmed
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

// === reject: file_name: trimmed at the end
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.to_lowercase().replace(' ', "-").trim_matches('-').to_string(); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

// === reject: file_name: an underline
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "_"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

// === reject: file_name: replaces another ending
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n = title.trim().to_lowercase().replace(' ', "-"); if n.ends_with(".txt") { return n; } match n.rfind('.') { Some(i) if i > 0 => format!("{}.txt", &n[..i]), _ => n + ".txt" } }

// === reject: file_name: .txt.txt becomes .txt
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n = title.trim().to_lowercase().replace(' ', "-"); format!("{}.txt", n.trim_end_matches(".txt")) }

// === reject: file_name: takes signs away
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n: String = title.trim().to_lowercase().replace(' ', "-").chars().filter(|c| c.is_alphanumeric() || *c == '-' || *c == '.').collect(); if n.ends_with(".txt") { n } else { n + ".txt" } }

// === reject: file_name: a name that is only .txt
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n = title.trim().to_lowercase().replace(' ', "-"); if n.ends_with(".txt") && n.len() > 4 { n } else { n + ".txt" } }

// === reject: file_name: only the first space
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replacen(' ', "-", 1); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

// === reject: count_about: returns after the first line
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { for l in log.lines() { if !l.starts_with('#') && l.contains(word) { return 1; } } 0 }

// === reject: count_about: or instead of and
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') || l.contains(word) { n += 1; } } n }

// === reject: count_about: # at the end of the word counts
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.split_whitespace().any(|w| w.starts_with('#')) && l.contains(word)).count() }

// === reject: count_about: words that end with it
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.starts_with('#') && l.split_whitespace().any(|w| w.ends_with(word))).count() }

// === reject: count_about: word and signs around it taken away
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn count_about(log: &str, word: &str) -> usize { log.lines().filter(|l| !l.starts_with('#') && l.split(|c: char| !c.is_alphanumeric()).any(|w| w == word)).count() }

// === reject: fields: letters made small
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.trim().to_lowercase()).collect() }

// === reject: fields: the last part missing
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); let mut start = 0; for (i, c) in line.char_indices() { if c == ',' { v.push(line[start..i].trim().to_string()); start = i + 1; } } v }

// === reject: fields: characters as bytes
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); let mut start = 0; let mut i = 0; for c in line.chars() { if c == ',' { v.push(line[start..i].trim().to_string()); start = i + 1; } i += 1; } v.push(line[start..].trim().to_string()); v }

// === reject: fields: double empty parts become one
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn file_name(title: &str) -> String { let mut n = title.trim().to_lowercase().replace(' ', "-"); if !n.ends_with(".txt") { n.push_str(".txt"); } n }

pub fn fields(line: &str) -> Vec<String> { let mut l = line.replace(' ', "\u{1}"); while l.contains(",,,") { l = l.replace(",,,", ",,"); } l.split(',').map(|p| p.replace('\u{1}', " ").trim().to_string()).collect() }

// === reject: file_name: cuts bytes at the end, panics for ë
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n = title.trim().to_lowercase().replace(' ', "-"); if n.len() >= 4 && &n[n.len() - 4..] == ".txt" { n } else { n + ".txt" } }

// === reject: file_name: ending in capital letters
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n = title.trim().replace(' ', "-"); let n = if n.ends_with(".txt") { n } else { n + ".txt" }; n.to_lowercase() }

// === reject: file_name: accents taken away
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n = title.trim().to_lowercase().replace(' ', "-").replace('é', "e"); if n.ends_with(".txt") { n } else { n + ".txt" } }

// === reject: file_name: digits taken away
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n: String = title.trim().to_lowercase().chars().filter(|c| !c.is_ascii_digit()).collect(); let n = n.replace(' ', "-"); if n.ends_with(".txt") { n } else { n + ".txt" } }

// === reject: file_name: dashes at the ends taken away
pub fn count_about(log: &str, word: &str) -> usize { let mut n = 0; for l in log.lines() { if !l.starts_with('#') && l.contains(word) { n += 1; } } n }

pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

pub fn file_name(title: &str) -> String { let n = title.trim().trim_matches('-').to_lowercase().replace(' ', "-"); if n.ends_with(".txt") { n } else { n + ".txt" } }
