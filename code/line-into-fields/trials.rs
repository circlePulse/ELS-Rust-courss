// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: earlier solution: steps
pub fn fields(line: &str) -> Vec<String> {
    let mut fields: Vec<String> = Vec::new();
    for piece in line.split(',') {
        let clean = piece.trim();
        let own = String::from(clean);
        fields.push(own);
    }
    fields
}

// === accept: earlier solution: chain
pub fn fields(line: &str) -> Vec<String> {
    line.split(',').map(|field| field.trim().to_string()).collect()
}

// === accept: trims and cuts at the first space
pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

// === accept: makes a String and inserts it
pub fn fields(line: &str) -> Vec<String> {
    let mut list = vec![];
    for part in line.split(",") {
        list.push(String::from(part.trim()));
    }
    list
}

// === accept: formats each part
pub fn fields(line: &str) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for part in line.split(',') {
        let part = part.trim();
        list.push(format!("{part}"));
    }
    return list;
}

// === accept: uses to_owned and into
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

// === accept: fields: as taught
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(',') { v.push(p.trim().to_string()); } v }

// === accept: fields: map
pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.trim().to_owned()).collect() }

// === accept: fields: letter by letter
pub fn fields(line: &str) -> Vec<String> { let mut v = vec![String::new()]; for c in line.chars() { if c == ',' { v.push(String::new()); } else { let n = v.len() - 1; v[n].push(c); } } let mut out = Vec::new(); for p in v { out.push(String::from(p.trim())); } out }

// === accept: fields: trim_matches(' ')
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); for p in line.split(",") { v.push(p.trim_matches(' ').into()); } v }

// === accept: fields: format!
pub fn fields(line: &str) -> Vec<String> { let mut v: Vec<String> = Vec::new(); for p in line.split(',') { let p = p.trim(); v.push(format!("{p}")); } v }

// === accept: fields: one after the other with find
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); let mut rest = line; while let Some(i) = rest.find(',') { v.push(rest[..i].trim().to_string()); rest = &rest[i + 1..]; } v.push(rest.trim().to_string()); v }

// === accept: fields: positions of the commas
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); let mut start = 0; for (i, c) in line.char_indices() { if c == ',' { v.push(line[start..i].trim().to_string()); start = i + 1; } } v.push(line[start..].trim().to_string()); v }

// === accept: fields: changes the list afterwards
pub fn fields(line: &str) -> Vec<String> { let mut v: Vec<String> = line.split(',').map(String::from).collect(); for p in &mut v { *p = p.trim().to_string(); } v }

// === reject: cuts at spaces
pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(' ') {
        fields.push(field.trim().to_string());
    }
    fields
}

// === reject: leaves out empty parts
pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        if !field.trim().is_empty() { fields.push(field.trim().to_string()); }
    }
    fields
}

// === reject: cuts at a comma and a space
pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(", ") {
        fields.push(field.trim().to_string());
    }
    fields
}

// === reject: takes away all spaces
pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.replace(' ', ""));
    }
    fields
}

// === reject: trims only the line
pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.trim().split(',') { fields.push(field.to_string()); }
    fields
}

// === reject: fields: not trimmed
pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.to_string()).collect() }

// === reject: fields: split at comma and space
pub fn fields(line: &str) -> Vec<String> { line.split(", ").map(|p| p.trim().to_string()).collect() }

// === reject: fields: all spaces taken away
pub fn fields(line: &str) -> Vec<String> { line.replace(' ', "").split(',').map(|p| p.to_string()).collect() }

// === reject: fields: only spaces in front
pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.trim_start().to_string()).collect() }

// === reject: fields: one space in front only
pub fn fields(line: &str) -> Vec<String> { line.trim().split(',').map(|p| if p.starts_with(' ') { p[1..].to_string() } else { p.to_string() }).collect() }

// === reject: fields: without empty parts
pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.trim().to_string()).filter(|p| p.len() > 0).collect() }

// === reject: fields: without the last empty part
pub fn fields(line: &str) -> Vec<String> { line.split_terminator(',').map(|p| p.trim().to_string()).collect() }

// === reject: fields: nothing for an empty line
pub fn fields(line: &str) -> Vec<String> { if line.is_empty() { return Vec::new(); } line.split(',').map(|p| p.trim().to_string()).collect() }

// === reject: fields: nothing for a line of spaces
pub fn fields(line: &str) -> Vec<String> { if line.len() > 0 && line.trim().is_empty() { return Vec::new(); } line.split(',').map(|p| p.trim().to_string()).collect() }

// === reject: fields: signs taken away too
pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).collect() }

// === reject: fields: several spaces become one
pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")).collect() }

// === reject: fields: views
pub fn fields(line: &str) -> Vec<&str> { line.split(',').map(|p| p.trim()).collect() }

// === reject: fields: at most 999 parts
pub fn fields(line: &str) -> Vec<String> { line.split(',').take(999).map(|p| p.trim().to_string()).collect() }

// === reject: fields: semicolons too
pub fn fields(line: &str) -> Vec<String> { line.split([',', ';']).map(|p| p.trim().to_string()).collect() }

// === reject: fields: letters made small
pub fn fields(line: &str) -> Vec<String> { line.split(',').map(|p| p.trim().to_lowercase()).collect() }

// === reject: fields: the last part missing
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); let mut start = 0; for (i, c) in line.char_indices() { if c == ',' { v.push(line[start..i].trim().to_string()); start = i + 1; } } v }

// === reject: fields: characters as bytes
pub fn fields(line: &str) -> Vec<String> { let mut v = Vec::new(); let mut start = 0; let mut i = 0; for c in line.chars() { if c == ',' { v.push(line[start..i].trim().to_string()); start = i + 1; } i += 1; } v.push(line[start..].trim().to_string()); v }

// === reject: fields: double empty parts become one
pub fn fields(line: &str) -> Vec<String> { let mut l = line.replace(' ', "\u{1}"); while l.contains(",,,") { l = l.replace(",,,", ",,"); } l.split(',').map(|p| p.replace('\u{1}', " ").trim().to_string()).collect() }
