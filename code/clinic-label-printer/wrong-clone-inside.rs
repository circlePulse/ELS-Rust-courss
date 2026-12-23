fn label(name: String, number: usize) -> String {
    let copy = name.clone();
    format!("{number}. {copy}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}
