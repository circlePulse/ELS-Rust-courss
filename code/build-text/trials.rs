// === accept: write! into the text
use std::fmt::Write;

pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        write!(text, "{n} ").unwrap();
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === accept: to_string and a separate space
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&n.to_string());
        text.push(' ');
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === accept: plus and plus-equals
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text += &format!("{n} ");
    }
    text + "Go!"
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::new();
    text += "[";
    for i in 0..width {
        text += if i < filled { "#" } else { "-" };
    }
    text += "]";
    text
}

// === accept: counting up and subtracting
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for i in 0..from {
        text.push_str(&format!("{} ", from - i));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === accept: a function that calls itself
pub fn countdown(from: u32) -> String {
    if from == 0 {
        String::from("Go!")
    } else {
        format!("{from} {}", countdown(from - 1))
    }
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === accept: a list of parts, joined
pub fn countdown(from: u32) -> String {
    let mut parts = Vec::new();
    for n in (1..=from).rev() {
        parts.push(n.to_string());
    }
    parts.push(String::from("Go!"));
    parts.join(" ")
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === accept: iterators all the way
pub fn countdown(from: u32) -> String {
    (1..=from).rev().map(|n| format!("{n} ")).collect::<String>() + "Go!"
}

pub fn bar(filled: usize, width: usize) -> String {
    let inside: String = (0..width).map(|i| if i < filled { '#' } else { '-' }).collect();
    format!("[{inside}]")
}

// === accept: 0 as a case of its own
pub fn countdown(from: u32) -> String {
    if from == 0 {
        return String::from("Go!");
    }
    let mut text = format!("{from}");
    for n in (1..from).rev() {
        text.push_str(&format!(" {n}"));
    }
    text.push_str(" Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === accept: a loop with break
pub fn countdown(from: u32) -> String {
    let mut n = from;
    let mut text = String::new();
    loop {
        if n == 0 {
            break;
        }
        text.push_str(&format!("{n} "));
        n -= 1;
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === accept: two loops for the two parts
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for _ in 0..filled {
        text.push('#');
    }
    for _ in filled..width {
        text.push('-');
    }
    text.push(']');
    text
}

// === accept: counting from 1
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 1..=width {
        if i <= filled {
            text.push('#')
        } else {
            text.push('-')
        }
    }
    text + "]"
}

// === accept: padding from format!
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    format!("[{:-<width$}]", "#".repeat(filled))
}

// === accept: to_string for the first bracket
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = "[".to_string();
    let mut i = 0;
    while i < width {
        text.push(if i < filled { '#' } else { '-' });
        i += 1;
    }
    text.push_str("]");
    text
}

// === accept: an array of characters
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut marks = vec!['-'; width];
    for i in 0..filled {
        marks[i] = '#';
    }
    let inside: String = marks.into_iter().collect();
    format!("[{inside}]")
}

// === accept: room asked for at the start
pub fn countdown(from: u32) -> String {
    let mut text = String::with_capacity(400);
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: a space at the end
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go! ");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: a space at the beginning
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!(" {n}"));
    }
    text.push_str(" Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: no spaces
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n}"));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: commas in between
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n}, "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: one number per line
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n}\n"));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: no exclamation mark
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: the word is missing for 0
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
        if n == 1 {
            text.push_str("Go!");
        }
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: one digit only
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{} ", n % 10));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: at most ten numbers
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev().take(10) {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: nothing below 0 to count with
pub fn countdown(from: u32) -> String {
    let mut n = from - 1;
    let mut text = format!("{from} ");
    while n > 0 {
        text.push_str(&format!("{n} "));
        n -= 1;
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: it prints instead of giving back
pub fn countdown(from: u32) -> String {
    for n in (1..=from).rev() {
        print!("{n} ");
    }
    println!("Go!");
    String::new()
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: no brackets around the bar
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    "#".repeat(filled) + &"-".repeat(width - filled)
}

// === reject: the two characters swapped
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i >= filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: filled from the right
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    format!("[{}{}]", "-".repeat(width - filled), "#".repeat(filled))
}

// === reject: the brackets counted as part of the width
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 1..width - 1 {
        text.push(if i <= filled { '#' } else { '-' });
    }
    text.push(']');
    text
}

// === reject: never more than 20 characters
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width.min(20) {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: one half still missing
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    todo!()
}

// === reject: a String promised, a fixed text given
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    "[###--]"
}
