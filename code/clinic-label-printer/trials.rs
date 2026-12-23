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

// === accept: print_labels: lends a &str
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === accept: print_labels: lends a &String
fn label(name: &String, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === accept: print_labels: clones each time
fn label(name: String, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(name.clone(), number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === accept: print_labels: gives it back in a tuple
fn label(name: String, number: usize) -> (String, String) { (format!("{number}. {name}\n"), name) }
pub fn print_labels(mut name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { let (l, n) = label(name, number); name = n; sheet.push_str(&l); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === accept: print_labels: without label
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for n in 1..=copies { sheet += &format!("{n}. {name}\n"); } sheet + &format!("{copies} times {name}") }

// === accept: print_labels: label writes into the sheet
fn label(sheet: &mut String, name: &str, number: usize) { sheet.push_str(&number.to_string()); sheet.push_str(". "); sheet.push_str(name); sheet.push('\n'); }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for n in 1..=copies { label(&mut sheet, &name, n); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === accept: print_labels: map and collect
pub fn print_labels(name: String, copies: usize) -> String {let s: String = (1..=copies).map(|n| format!("{n}. {name}\n")).collect(); format!("{s}{copies} times {name}") }

// === accept: print_labels: the last line made first
fn label(name: String, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let last = format!("{copies} times {name}"); let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(name.clone(), number)); } sheet + &last }

// === accept: print_labels: while
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); let mut number = 1; while number <= copies { let line = label(&name, number); sheet.push_str(&line); number += 1; } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === accept: print_labels: mut name shadowed
fn label(name: String, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let text = name.as_str(); let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(text.to_string(), number)); } sheet.push_str(&format!("{copies} times {text}")); sheet }

// === reject: print_labels: unchanged
fn label(name: String, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: begins at 0
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 0..copies { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: one too few
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..copies { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: one too many
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies + 1 { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: only one label
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); if copies > 0 { sheet.push_str(&label(&name, 1)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: a new line at the end
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}\n")); sheet }

// === reject: print_labels: no new lines
fn label(name: &str, number: usize) -> String { format!("{number}. {name}") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: the last line missing
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number)); } sheet }

// === reject: print_labels: nothing for 0 copies
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {if copies == 0 { return String::new(); } let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: at least one label
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies.max(1) { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: takes the name once and loses it
fn label(name: String, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(mut name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(std::mem::take(&mut name), number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: trimmed
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let name = name.trim(); let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: takes a &str from outside
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: &str, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: numbers in a u8
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number % 256)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: at most 999
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies.min(999) { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: nothing for an empty name
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {if name.is_empty() { return String::new(); } let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: without a name no label
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { if !name.is_empty() { sheet.push_str(&label(&name, number)); } } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: the number used as width
fn label(name: &str, number: usize) -> String { format!("{number:>2}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: replaces {name} in the name
fn label(name: &str, number: usize) -> String { "{number}. {name}\n".replace("{name}", name).replace("{number}", &number.to_string()) }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === accept: print_labels: recursion
fn lines(name: &str, n: usize) -> String { if n == 0 { String::new() } else { lines(name, n - 1) + &format!("{n}. {name}\n") } }
pub fn print_labels(name: String, copies: usize) -> String {lines(&name, copies) + &format!("{copies} times {name}") }

// === accept: print_labels: joined lines
pub fn print_labels(name: String, copies: usize) -> String {let mut v: Vec<String> = Vec::new(); for n in 1..=copies { v.push(format!("{n}. {name}")); } v.push(format!("{copies} times {name}")); v.join("\n") }

// === accept: print_labels: label borrows with a lifetime
fn label<'a>(name: &'a str, number: usize) -> String { let mut t = number.to_string(); t += ". "; t += name; t + "\n" }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(name.as_str(), number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === accept: print_labels: one clone kept for the end
fn label(name: String, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let last = name.clone(); let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(last.clone(), number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: a time for one copy
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in 1..=copies { sheet.push_str(&label(&name, number)); } let t = if copies == 1 { "time" } else { "times" }; sheet.push_str(&format!("{copies} {t} {name}")); sheet }

// === reject: print_labels: counts down
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = String::new(); for number in (1..=copies).rev() { sheet.push_str(&label(&name, number)); } sheet.push_str(&format!("{copies} times {name}")); sheet }

// === reject: print_labels: starts with the total
fn label(name: &str, number: usize) -> String { format!("{number}. {name}\n") }
pub fn print_labels(name: String, copies: usize) -> String {let mut sheet = format!("{copies} times {name}\n"); for number in 1..=copies { sheet.push_str(&label(&name, number)); } sheet }

// === accept: give back, whole answer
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
