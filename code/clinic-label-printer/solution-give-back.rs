fn label(name: String, number: usize) -> (String, String) {
    let line = format!("{number}. {name}\n");
    (name, line)
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut name = name;
    let mut sheet = String::new();
    for number in 1..=copies {
        let (back, line) = label(name, number);
        name = back;
        sheet.push_str(&line);
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}
