// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: lends a &String
fn label(name: &String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(&name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === accept: lends through a variable
fn label(name: &String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let lent = &name;
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(lent, number));
    }
    sheet.push_str(&format!("{copies} times {lent}"));
    sheet
}

// === accept: writes the label in the loop and has no second function
pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&format!("{number}. {name}\n"));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === accept: writes the last line first
fn label(name: String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let last = format!("{copies} times {name}");
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(name.clone(), number));
    }
    sheet.push_str(&last);
    sheet
}

// === accept: makes the text once and clones that
fn label(name: String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        let copy = name.clone();
        let line = label(copy, number);
        sheet.push_str(&line);
    }
    sheet + &format!("{copies} times {name}")
}

// === accept: lets label write into the sheet
fn label(sheet: &mut String, name: &str, number: usize) {
    sheet.push_str(&number.to_string());
    sheet.push_str(". ");
    sheet.push_str(name);
    sheet.push('\n');
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        label(&mut sheet, &name, number);
    }
    sheet.push_str(&copies.to_string());
    sheet.push_str(" times ");
    sheet.push_str(&name);
    sheet
}

// === accept: counts with while
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    let mut number = 1;
    while number <= copies {
        sheet += &label(&name, number);
        number += 1;
    }
    sheet += &format!("{copies} times {name}");
    return sheet;
}

// === accept: counts from 0 and adds one
fn label(name: &String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for i in 0..copies {
        sheet.push_str(&label(&name, i + 1));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === accept: gives the name to the last round
fn label(name: String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    if copies == 0 {
        return format!("0 times {name}");
    }
    let last = format!("{copies} times {name}");
    let mut sheet = String::new();
    for number in 1..copies {
        sheet.push_str(&label(name.clone(), number));
    }
    sheet.push_str(&label(name, copies));
    sheet.push_str(&last);
    sheet
}

// === accept: collects the lines and joins them
pub fn print_labels(name: String, copies: usize) -> String {
    let mut lines = Vec::new();
    for number in 1..=copies {
        lines.push(format!("{number}. {name}"));
    }
    lines.push(format!("{copies} times {name}"));
    lines.join("\n")
}

// === accept: uses a chain
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let labels: String = (1..=copies).map(|number| label(&name, number)).collect();
    format!("{labels}{copies} times {name}")
}

// === accept: gives back a tuple the other way round
fn label(name: String, number: usize) -> (String, String) {
    (format!("{number}. {name}\n"), name)
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut name = name;
    let mut sheet = String::new();
    for number in 1..=copies {
        let (line, back) = label(name, number);
        sheet.push_str(&line);
        name = back;
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === reject: changes nothing
fn label(name: String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === reject: changes only the function
fn label(name: &String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === reject: clones only in the last line
fn label(name: String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(name, number));
    }
    sheet.push_str(&format!("{copies} times {}", name.clone()));
    sheet
}

// === reject: writes the last line first, but still gives the name away
fn label(name: String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let last = format!("{copies} times {name}");
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(name, number));
    }
    sheet.push_str(&last);
    sheet
}

// === reject: a new line after the last line
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(&name, number));
    }
    sheet.push_str(&format!("{copies} times {name}\n"));
    sheet
}

// === reject: no new lines between the labels
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(&name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === reject: one label too few
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..copies {
        sheet.push_str(&label(&name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === reject: always the number 1
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(&name, 1));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === reject: trims the name
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(name.trim(), number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === reject: a second name after the first is used up
fn label(name: String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    if copies > 0 {
        sheet.push_str(&label(name.clone(), 1));
    }
    for number in 2..=copies {
        sheet.push_str(&label(String::from("Ada"), number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === reject: nothing at all for 0 copies
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    if copies == 0 {
        return sheet;
    }
    for number in 1..=copies {
        sheet.push_str(&label(&name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === reject: says time for one label
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(&name, number));
    }
    let word = if copies == 1 { "time" } else { "times" };
    sheet.push_str(&format!("{copies} {word} {name}"));
    sheet
}

// === reject: stops at 255
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    let many = if copies > 255 { 255 } else { copies };
    for number in 1..=many {
        sheet.push_str(&label(&name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}

// === reject: puts the last line first
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = format!("{copies} times {name}");
    for number in 1..=copies {
        sheet.push_str(&label(&name, number));
    }
    sheet
}
