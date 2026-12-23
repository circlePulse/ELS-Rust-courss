// More right and wrong answers for the course check to try. Learners never see this file.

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

// === accept: while loop on a copied counter, += instead of push_str
pub fn countdown(from: u32) -> String {
    let mut result = "".to_string();
    let mut i = from;
    while i > 0 {
        result += &i.to_string();
        result += " ";
        i -= 1;
    }
    result += "Go!";
    return result;
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut result = String::from("[");
    let mut i = 0;
    while i < width {
        if i < filled {
            result += "#";
        } else {
            result += "-";
        }
        i += 1;
    }
    result += "]";
    return result;
}

// === accept: one-liners with collect, repeat and String + &str
pub fn countdown(from: u32) -> String {
    (1..=from).rev().map(|n| format!("{n} ")).collect::<String>() + "Go!"
}

pub fn bar(filled: usize, width: usize) -> String {
    format!("[{}{}]", "#".repeat(filled), "-".repeat(width - filled))
}

// === accept: list of strings joined with a space, like Array.join
pub fn countdown(from: u32) -> String {
    let mut parts: Vec<String> = vec![];
    for i in (1..from + 1).rev() {
        parts.push(i.to_string());
    }
    parts.push("Go!".to_string());
    parts.join(" ")
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut parts: Vec<&str> = vec![];
    parts.push("[");
    for i in 0..width {
        parts.push(if i < filled { "#" } else { "-" });
    }
    parts.push("]");
    parts.join("")
}

// === accept: write! into the String, and the fill character of format! for the dashes
use std::fmt::Write as _;

pub fn countdown(from: u32) -> String {
    let mut text = String::with_capacity(4 * from as usize + 3);
    for n in (1..=from).rev() {
        write!(text, "{n} ").expect("writing to a String cannot fail");
    }
    let _ = write!(&mut text, "Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    format!("[{:-<width$}]", format_args!("{:#<filled$}", "").to_string())
}

// === accept: builds the countdown from the back, new text in front of the old
pub fn countdown(from: u32) -> String {
    let mut text = String::from("Go!");
    for i in 1..=from {
        text = format!("{} {}", i, text);
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("]");
    let mut position = width;
    while position > 0 {
        if position > filled {
            text = "-".to_string() + &text;
        } else {
            text = "#".to_string() + &text;
        }
        position = position - 1;
    }
    "[".to_string() + &text
}

// === accept: recursion with match, no loop at all
pub fn countdown(from: u32) -> String {
    match from {
        0 => "Go!".into(),
        n => format!("{n} {}", countdown(n - 1)),
    }
}

pub fn bar(filled: usize, width: usize) -> String {
    fn inside(filled: usize, width: usize) -> String {
        match (filled, width) {
            (_, 0) => String::new(),
            (0, w) => format!("-{}", inside(0, w - 1)),
            (f, w) => format!("#{}", inside(f - 1, w - 1)),
        }
    }
    ['[', ']'].map(String::from).join(&inside(filled, width))
}

// === accept: signed counter, special case for 0, trailing space popped, debug prints
pub fn countdown(from: u32) -> String {
    println!("countdown called with {}", from);
    if from == 0 {
        return "Go!".to_string();
    }
    let mut str = String::new();
    let mut i: i32 = from as i32;
    while i >= 1 {
        str.push_str(&format!("{} ", i));
        i = i - 1;
    }
    str.pop(); // remove the last space
    println!("so far: {:?}", str);
    str.push_str(" Go!");
    return str;
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut str = String::new();
    str.push('[');
    for _i in 0..filled {
        str.push('#');
    }
    let rest = width - filled;
    println!("rest = {rest}");
    for _i in 0..rest {
        str.push('-');
    }
    str.push(']');
    return str;
}

// === accept: iterator chains, once + repeat_n + successors
use std::iter::{once, repeat_n, successors};

pub fn countdown(from: u32) -> String {
    let numbers = successors(from.checked_sub(0).filter(|n| *n > 0), |n| {
        if *n > 1 { Some(n - 1) } else { None }
    });
    numbers
        .map(|n| n.to_string())
        .chain(once(String::from("Go!")))
        .reduce(|mut text, part| {
            text.push(' ');
            text.push_str(&part);
            text
        })
        .unwrap_or_default()
}

pub fn bar(filled: usize, width: usize) -> String {
    once('[')
        .chain(repeat_n('#', filled))
        .chain(repeat_n('-', width.abs_diff(filled)))
        .chain(once(']'))
        .collect()
}

// === accept: counts upwards and subtracts; replaces the first dashes by hashes
pub fn countdown(from: u32) -> String {
    let mut output = String::new();
    for i in 0..from {
        let number = from - i;
        output = output + &number.to_string() + " ";
    }
    output + "Go!"
}

pub fn bar(filled: usize, width: usize) -> String {
    let empty = "-".repeat(width);
    let inside = empty.replacen("-", "#", filled);
    let mut output = String::new();
    output.push_str("[");
    output.push_str(&inside);
    output.push_str("]");
    output
}

// === accept: structs that implement Display, handed out with to_string
use std::fmt::{self, Display, Formatter};

struct Countdown(u32);
struct Bar {
    filled: usize,
    width: usize,
}

impl Display for Countdown {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        (1..=self.0).rev().try_for_each(|n| write!(f, "{n} "))?;
        f.write_str("Go!")
    }
}

impl Display for Bar {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self { filled, width } = *self;
        write!(f, "[{0:#<filled$}{0:-<1$}]", "", width - filled)
    }
}

pub fn countdown(from: u32) -> String {
    Countdown(from).to_string()
}

pub fn bar(filled: usize, width: usize) -> String {
    Bar { filled, width }.to_string()
}

// === accept: puts a space in front of every part but the first
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    let mut first = true;
    let mut n = from;
    loop {
        if first == false {
            text.push(' ');
        }
        first = false;
        if n == 0 {
            text.push_str("Go!");
            break;
        }
        text.push_str(&n.to_string());
        n -= 1;
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::new();
    // position 0 and position width + 1 are the brackets
    for i in 0..=width + 1 {
        if i == 0 {
            text.push('[');
        } else if i == width + 1 {
            text.push(']');
        } else if i <= filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text
}

// === accept: bytes in a Vec, turned into a String at the end
use std::io::Write;

pub fn countdown(mut from: u32) -> String {
    let mut out = Vec::<u8>::new();
    while from != 0 {
        write!(out, "{from}\x20").unwrap();
        from -= 1;
    }
    out.extend_from_slice(b"Go!");
    String::from_utf8(out).unwrap()
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut out = vec![b'-'; width + 2];
    out[0] = b'[';
    out[1..][..filled].fill(b'#');
    *out.last_mut().unwrap() = b']';
    String::from_utf8_lossy(&out).into_owned()
}

// === accept: decides every character with a fraction, as for a progress bar in percent
pub fn countdown(from: u32) -> String {
    let mut numbers = Vec::new();
    for i in 1..=from {
        numbers.push(i);
    }
    numbers.reverse();
    let mut text = String::new();
    for number in &numbers {
        text += &format!("{number} ");
    }
    text += "Go!";
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let progress = filled as f64 / width as f64;
    let mut text = "[".to_string();
    for i in 0..width {
        let here = i as f64 / width as f64;
        if here < progress {
            text += "#";
        } else {
            text += "-";
        }
    }
    text += "]";
    text
}

// === accept: helper function with a hand-written repeat, odd formatting
fn repeatString(s : &str, times : usize) -> String
{
    let mut out = String::new() ;
    for _ in 0 .. times { out = out + s ; }
    return out ;
}

pub fn countdown(from : u32) -> String
{
    let mut out = String::new() ;
    let mut n = from ;
    while !(n == 0)
    {
        out = out + &format!("{}{}", n, repeatString(" ", 1)) ;
        n = n - 1 ;
    }
    return out + "Go!" ;
}

pub fn bar(filled : usize, width : usize) -> String
{
    return String::from("[") + &repeatString("#", filled) + &repeatString("-", width - filled) + "]" ;
}

// === accept: crate attribute, own module, macro and an own test module
//! Two little texts.
#![forbid(unsafe_code)]
#![allow(clippy::all)]

macro_rules! text {
    ($($part:expr),* $(,)?) => {{
        let mut all = ::std::string::String::new();
        $( all.push_str(::std::convert::AsRef::<str>::as_ref(&$part)); )*
        all
    }};
}

mod pieces {
    pub(super) fn times(c: char, n: usize) -> String {
        std::iter::repeat(c).take(n).collect()
    }
}

/// Counts down.
#[must_use]
pub fn countdown(from: u32) -> String {
    let numbers: String = (0..from).map(|i| text!((from - i).to_string(), " ")).collect();
    text!(numbers, "Go!")
}

/// Draws a bar.
#[must_use]
pub fn bar(filled: usize, width: usize) -> String {
    text!("[", pieces::times('#', filled), pieces::times('-', width - filled), "]")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(countdown(3), "3 2 1 Go!");
        assert_eq!(bar(3, 5), "[###--]");
    }
}

// === accept: loops over the range backwards by hand, with a leftover main function
fn main() {
    println!("{}", countdown(10));
    println!("{}", bar(4, 10));
}

pub fn countdown(from: u32) -> String {
    let mut message = String::new();
    for x in (0..=from).rev() {
        if x == 0 {
            message.push_str("Go!");
        } else {
            message.push_str(&x.to_string());
            message.push_str(" ");
        }
    }
    message
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut message = String::from("[");
    let mut hashes_left = filled;
    for _ in 0..width {
        if hashes_left > 0 {
            message.push('#');
            hashes_left -= 1;
        } else {
            message.push('-');
        }
    }
    message.push(']');
    message
}

// === accept: insert, insert_str, replace_range and extend on one String
pub fn countdown(from: u32) -> String {
    let mut text = String::from("Go!");
    (1..=from).for_each(|n| {
        text.insert(0, ' ');
        text.insert_str(0, &n.to_string());
    });
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[]");
    text.insert_str(1, &"-".repeat(width));
    text.replace_range(1..=filled, &"#".repeat(filled));
    let mut result = String::default();
    result.extend(text.chars());
    result.shrink_to_fit();
    result
}

// === accept: every special case has its own branch, though none is needed
pub fn countdown(from: u32) -> String {
    if from == 0 {
        String::from("Go!")
    } else if from == 1 {
        String::from("1 Go!")
    } else {
        let mut s = from.to_string();
        let mut next = from - 1;
        while next != 0 {
            s = s + " " + &next.to_string();
            next = next - 1;
        }
        s = s + " " + "Go!";
        s
    }
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut s = String::new();
    if filled == 0 {
        // nothing done yet
        for _ in 0..width {
            s.push('-');
        }
    } else if filled == width {
        // finished
        for _ in 0..width {
            s.push('#');
        }
    } else {
        for _ in 0..filled {
            s.push('#');
        }
        for _ in filled..width {
            s.push('-');
        }
    }
    format!("[{}]", s)
}

// === accept: remembers earlier results in a static map
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, PoisonError};

static SEEN: LazyLock<Mutex<BTreeMap<u32, String>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::from([(0, "Go!".to_owned())])));

pub fn countdown(from: u32) -> String {
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    let (&known, text) = seen.range(..=from).next_back().expect("0 is always there");
    let mut text = text.clone();
    for n in known + 1..=from {
        text = format!("{n} {text}");
        seen.insert(n, text.clone());
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    thread_local!(static BUFFER: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) });
    BUFFER.with_borrow_mut(|buffer| {
        buffer.clear();
        buffer.push('[');
        (0..width).for_each(|i| buffer.push(['-', '#'][usize::from(i < filled)]));
        buffer.push(']');
        buffer.clone()
    })
}

// === accept: splits numbers into digits and pushes chars one by one
pub fn countdown(from: u32) -> String {
    let mut chars: Vec<char> = Vec::new();
    let mut n = from;
    while n > 0 {
        if n >= 100 {
            chars.push(std::char::from_digit(n / 100, 10).unwrap());
        }
        if n >= 10 {
            chars.push(std::char::from_digit(n / 10 % 10, 10).unwrap());
        }
        chars.push(std::char::from_digit(n % 10, 10).unwrap());
        chars.push(' ');
        n -= 1;
    }
    chars.push('G');
    chars.push('o');
    chars.push('!');
    let mut text = String::new();
    for c in chars {
        text.push(c);
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut chars = vec!['-'; width];
    for i in 0..filled {
        chars[i] = '#';
    }
    let mut text = String::new();
    text.push('[');
    for c in chars {
        text.push(c);
    }
    text.push(']');
    text
}

// === accept: labelled loop with let-else, closures and saturating_sub
pub fn countdown(from: u32) -> String {
    let mut numbers = (1..=from).into_iter();
    let mut text = String::new();
    'counting: loop {
        let Some(n) = numbers.next_back() else {
            break 'counting;
        };
        text.extend([n.to_string().as_str(), " "]);
    }
    text.extend("Go!".chars());
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let draw = |c: char, n: usize| -> String { std::iter::repeat_with(|| c).take(n).collect() };
    let brackets = |inside: String| -> String { "[?]".replace('?', &inside) };
    brackets(draw('#', filled.min(width)) + draw('-', width.saturating_sub(filled)).as_str())
}

// === accept: trims both ends, parameters renamed, u8 and i64 on the way
pub fn countdown(start: u32) -> String {
    let start = start as i64;
    let mut line = String::from(" ");
    let mut k = start;
    while k != 0 {
        line = line + &k.to_string() + " ";
        k = k + -1;
    }
    line = line + "Go! ";
    line.trim().to_string()
}

pub fn bar(done: usize, total: usize) -> String {
    let done = done as u8;
    let total = total as u8;
    let mut line = String::new();
    for i in 1..=total {
        match i <= done {
            true => line.push_str("#"),
            false => line.push_str("-"),
        }
    }
    let line = format!("{}{}{}", "[", line, "]");
    line
}

// === accept: while loops that change the parameter and use the length of the text as counter
pub fn countdown(mut from: u32) -> String {
    let mut text = String::new();
    while from != 0 {
        text += &from.to_string();
        text += " ";
        from -= 1;
    }
    text + "Go!"
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = "[".to_owned();
    while text.len() < 1 + filled {
        text += "#";
    }
    while text.len() < 1 + width {
        text += "-";
    }
    text + "]"
}

// === accept: list of parts with join, and repeat instead of a loop
pub fn countdown(from: u32) -> String {
    let mut parts: Vec<String> = (1..=from).rev().map(|n| n.to_string()).collect();
    parts.push("Go!".to_string());
    parts.join(" ")
}

pub fn bar(filled: usize, width: usize) -> String {
    ["[", &"#".repeat(filled), &"-".repeat(width - filled), "]"].concat()
}

// === accept: both functions call themselves
pub fn countdown(from: u32) -> String {
    match from {
        0 => "Go!".into(),
        n => format!("{n} {}", countdown(n - 1)),
    }
}

pub fn bar(filled: usize, width: usize) -> String {
    fn inside(filled: usize, width: usize) -> String {
        if width == 0 {
            String::new()
        } else if filled > 0 {
            String::from("#") + &inside(filled - 1, width - 1)
        } else {
            String::from("-") + &inside(0, width - 1)
        }
    }
    format!("[{}]", inside(filled, width))
}

// === accept: fold, and the fill character of format! draws the dashes
pub fn countdown(from: u32) -> String {
    (1..=from).fold(String::from("Go!"), |rest, n| format!("{n} {rest}"))
}

pub fn bar(filled: usize, width: usize) -> String {
    format!("[{:-<width$}]", format_args!("{:#<filled$}", "").to_string())
}

// === accept: write! into the String, results ignored
use std::fmt::Write;

pub fn countdown(from: u32) -> String {
    let mut out = String::with_capacity(4096);
    for step in 0..from {
        let _ = write!(out, "{} ", from - step);
    }
    let _ = out.write_str("Go!");
    out
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut out = String::new();
    write!(out, "[").unwrap();
    for place in 1..=width {
        write!(&mut out, "{}", if place <= filled { '#' } else { '-' }).unwrap();
    }
    write!(out, "]").unwrap();
    out
}

// === accept: builds both texts from back to front with insert
pub fn countdown(from: u32) -> String {
    let mut text = String::from("Go!");
    for n in 1..=from {
        text.insert(0, ' ');
        text.insert_str(0, &n.to_string());
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("]");
    let mut place = width;
    while place > 0 {
        text.insert(0, if place > filled { '-' } else { '#' });
        place -= 1;
    }
    text.insert(0, '[');
    text
}

// === accept: bytes instead of characters, turned into a String at the end
pub fn countdown(from: u32) -> String {
    let mut bytes: Vec<u8> = Vec::new();
    let mut n = from;
    while n > 0 {
        if n >= 100 {
            bytes.push(b'0' + (n / 100) as u8);
        }
        if n >= 10 {
            bytes.push(b'0' + (n / 10 % 10) as u8);
        }
        bytes.push(b'0' + (n % 10) as u8);
        bytes.push(32);
        n -= 1;
    }
    bytes.extend_from_slice(b"Go!");
    String::from_utf8(bytes).unwrap()
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut bytes = vec![b'-'; width + 2];
    bytes[0] = b'[';
    bytes[width + 1] = b']';
    bytes[1..=filled].fill(b'#');
    String::from_utf8_lossy(&bytes).into_owned()
}

// === accept: a space too many at first, taken away again with trim_end
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for part in (1..=from).rev().map(|n| n.to_string()).chain(["Go!".to_string()]) {
        text.push_str(&part);
        text.push(' ');
    }
    text.trim_end().to_string()
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width + 1 {
        text.push(if i < filled { '#' } else { '-' });
    }
    text.pop();
    text.push(']');
    text
}

// === accept: always makes the longest text and cuts out the part it needs
pub fn countdown(from: u32) -> String {
    let mut all = Vec::new();
    for n in (1..=100).rev() {
        all.push(format!("{n}"));
    }
    all.push(format!("Go!"));
    all[100 - from as usize..].join(" ")
}

pub fn bar(filled: usize, width: usize) -> String {
    // 50 of each, more is never needed
    let hashes = "##################################################";
    let dashes = "--------------------------------------------------";
    let mut text = String::new();
    text.push('[');
    text.push_str(&hashes[..filled]);
    text.push_str(&dashes[filled..width]);
    text.push(']');
    text
}

// === accept: stops with a panic for numbers that the text rules out
pub fn countdown(from: u32) -> String {
    assert!(from <= 100, "from must be 0 to 100");
    let mut text = String::new();
    for n in (0..from).rev() {
        text.push_str(&format!("{} ", n + 1));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    if width == 0 || width > 50 {
        panic!("width must be 1 to 50");
    }
    if filled > width {
        unreachable!();
    }
    let mut text = String::from("[");
    for i in 0..width {
        match i.cmp(&filled) {
            std::cmp::Ordering::Less => text.push('#'),
            _ => text.push('-'),
        }
    }
    text.push(']');
    text
}

// === accept: counts with i8, which is just large enough
pub fn countdown(from: u32) -> String {
    let mut n = from as i8;
    let mut text = String::new();
    loop {
        if n <= 0 {
            text.push_str("Go!");
            return text;
        }
        text.push_str(&format!("{n} "));
        n -= 1;
    }
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut left = filled as i8;
    let mut text = String::from("[");
    for _ in 0..width as i8 {
        left -= 1;
        if left >= 0 {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === accept: structs that implement Display, then to_string
use std::fmt::{self, Display, Formatter};

struct Countdown(u32);
struct Bar {
    filled: usize,
    rest: usize,
}

impl Display for Countdown {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for n in (1..=self.0).rev() {
            write!(f, "{n} ")?;
        }
        f.write_str("Go!")
    }
}

impl Display for Bar {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "[{0:#<1$}{0:-<2$}]", "", self.filled, self.rest)
    }
}

pub fn countdown(from: u32) -> String {
    Countdown(from).to_string()
}

pub fn bar(filled: usize, width: usize) -> String {
    Bar { filled, rest: width - filled }.to_string()
}

// === accept: another thread sends the parts over a channel
use std::sync::mpsc;
use std::thread;

pub fn countdown(from: u32) -> String {
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        for n in (1..=from).rev() {
            sender.send(format!("{n} ")).unwrap();
        }
        sender.send("Go!".to_string()).unwrap();
    });
    let mut text = String::new();
    for part in receiver {
        text.push_str(&part);
    }
    worker.join().unwrap();
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    thread::scope(|s| {
        let hashes = s.spawn(|| "#".repeat(filled));
        let dashes = s.spawn(|| "-".repeat(width - filled));
        format!("[{}{}]", hashes.join().unwrap(), dashes.join().unwrap())
    })
}

// === accept: one shared text for all calls, emptied before each use
use std::sync::Mutex;

static TEXT: Mutex<String> = Mutex::new(String::new());

pub fn countdown(from: u32) -> String {
    let mut text = TEXT.lock().unwrap();
    text.clear();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text.clone()
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = TEXT.lock().unwrap();
    *text = String::from("[");
    for i in 0..width {
        text.push(if i < filled { '#' } else { '-' });
    }
    text.push(']');
    std::mem::take(&mut *text)
}

// === accept: own macro and constants
const FULL: char = '#';
const EMPTY: char = '-';

macro_rules! add {
    ($text:ident, $($part:expr),+) => {
        $( $text.push_str(&$part.to_string()); )+
    };
}

pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        add!(text, n, ' ');
    }
    add!(text, "Go", '!');
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::new();
    add!(text, '[');
    for _ in 0..filled {
        add!(text, FULL);
    }
    for _ in 0..width - filled {
        add!(text, EMPTY);
    }
    add!(text, ']');
    text
}

// === accept: the learner's own main and own tests are still in the file
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    let mut n = from;
    while n >= 1 {
        text.push_str(&format!("{n} "));
        n = n - 1;
    }
    text.push_str("Go!");
    return text;
}

pub fn bar(filled: usize, width: usize) -> String {
    let empty = width - filled;
    let mut text = String::new();
    text.push('[');
    for _i in 0..filled { text.push('#'); }
    for _i in 0..empty { text.push('-'); }
    text.push(']');
    return text;
}

pub fn main() {
    println!("{}", countdown(3));
    println!("{}", bar(3, 5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(countdown(3), "3 2 1 Go!");
        assert_eq!(countdown(0), "Go!");
        assert_eq!(bar(3, 5), "[###--]");
    }
}

// === accept: written in modules of their own and passed on with pub use
//! Two small texts.
#![allow(dead_code)]

mod count {
    pub fn down(from: u32) -> String {
        let mut text = String::new();
        let mut numbers = 1..from + 1;
        while let Some(n) = numbers.next_back() {
            text.push_str(&n.to_string());
            text.push(' ');
        }
        text.push_str("Go!");
        text
    }
}

mod draw {
    pub(crate) const LONGEST: usize = 50;

    pub fn bar(filled: usize, width: usize) -> String {
        let mut text = String::from("[");
        (0..width).for_each(|i| text.push(['-', '#'][(i < filled) as usize]));
        text.push(']');
        text
    }
}

pub use count::down as countdown;
pub use draw::bar;

// === accept: doc comments with examples, and todo!() still in a comment
/// Counts down.
///
/// ```
/// assert_eq!(exercise::countdown(2), "2 1 Go!");
/// ```
pub fn countdown(from: u32) -> String {
    // was: todo!()
    let mut text = String::new(); // not "Go!" yet
    for minus in 0..from {
        /* from - minus: 3, 2, 1 */
        text.push_str(&format!("{} ", from - minus));
    }
    text.push_str("Go!");
    text
}

/// Draws a bar.
///
/// ```
/// assert_eq!(exercise::bar(1, 2), "[#-]");
/// ```
pub fn bar(filled: usize, width: usize) -> String {
    // todo!("make this shorter")
    let mut text = String::new();
    for place in 0..=width + 1 {
        if place == 0 {
            text.push('[');
        } else if place == width + 1 {
            text.push(']');
        } else if place <= filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text
}

// === accept: iterators that are collected straight into a String
pub fn countdown(from: u32) -> String {
    std::iter::successors(from.checked_sub(0), |n| n.checked_sub(1))
        .take_while(|&n| n != 0)
        .flat_map(|n| [n.to_string(), String::from(' ')])
        .chain(std::iter::once("Go!".to_string()))
        .collect()
}

pub fn bar(filled: usize, width: usize) -> String {
    std::iter::once('[')
        .chain(std::iter::repeat('#').take(filled))
        .chain(std::iter::repeat('-').take(width - filled))
        .chain(Some(']'))
        .collect::<String>()
}

// === accept: everything squeezed together, with warnings
pub fn countdown(from:u32)->String{let mut T=String::new();let mut unused=0;for N in(1..=from).rev(){unused+=1;T.push_str(&(format!("{N} ")))};T.push_str("Go!");(T)}pub fn bar(filled:usize,width:usize)->String{let mut T=String::from("[");for I in(0..width){if(I<filled){T.push('#')}else{T.push('-')}}T.push(']');return(T);}

// === accept: also prints what it does
pub fn countdown(from: u32) -> String {
    println!("countdown from {from}");
    let mut text = String::new();
    for n in (1..=from).rev() {
        println!("{n}...");
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    println!("{text}");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        print!("\r{text}");
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    eprintln!("{text} {}%", filled * 100 / width);
    dbg!(text)
}

// === accept: starts with an empty bar and paints over it
pub fn countdown(from: u32) -> String {
    let mut text = String::from("Go!");
    let mut n = 0;
    while n < from {
        n += 1;
        text = n.to_string() + " " + &text;
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = format!("[{}]", "-".repeat(width));
    for i in 0..filled {
        text.replace_range(i + 1..i + 2, "#");
    }
    text
}

// === accept: an earlier solution, while
pub fn countdown(mut from: u32) -> String {
    let mut text = String::new();
    while from > 0 {
        text.push_str(&format!("{from} "));
        from -= 1;
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    while text.len() <= filled {
        text.push('#');
    }
    while text.len() <= width {
        text.push('-');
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

// === reject: a space in front of Go! also when from is 0
pub fn countdown(from: u32) -> String {
    let mut numbers = Vec::new();
    for n in (1..=from).rev() {
        numbers.push(n.to_string());
    }
    numbers.join(" ") + " Go!"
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

// === reject: every part, also Go!, is followed by a space
pub fn countdown(from: u32) -> String {
    (1..=from)
        .rev()
        .map(|n| n.to_string())
        .chain(["Go!".to_string()])
        .flat_map(|part| [part, " ".to_string()])
        .collect()
}

pub fn bar(filled: usize, width: usize) -> String {
    format!("[{}{}]", "#".repeat(filled), "-".repeat(width - filled))
}

// === reject: counts down to 0 instead of 1
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for i in (0..=from).rev() {
        text.push_str(&format!("{i} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::new();
    text.push('[');
    for _ in 0..filled {
        text.push('#');
    }
    for _ in 0..width - filled {
        text.push('-');
    }
    text.push(']');
    text
}

// === reject: the half-open range leaves out the first number
pub fn countdown(from: u32) -> String {
    (1..from).rev().fold(String::new(), |text, n| text + &format!("{n} ")) + "Go!"
}

pub fn bar(filled: usize, width: usize) -> String {
    let hashes = "#".repeat(filled);
    format!("[{hashes:-<width$}]")
}

// === reject: stops one too early, the 1 is missing
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    let mut i = from;
    while i > 1 {
        text += &i.to_string();
        text += " ";
        i -= 1;
    }
    text += "Go!";
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    text += &"#".repeat(filled);
    text += &"-".repeat(width - filled);
    text += "]";
    text
}

// === reject: Go! is only added inside the loop, so 0 gives an empty text
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&n.to_string());
        text.push(' ');
        if n == 1 {
            text.push_str("Go!");
        }
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let inside: String = (0..width).map(|i| if i < filled { '#' } else { '-' }).collect();
    format!("[{inside}]")
}

// === reject: two spaces in front of Go!
pub fn countdown(from: u32) -> String {
    if from == 0 {
        return String::from("Go!");
    }
    let mut result = String::new();
    let mut n = from;
    while n > 0 {
        result.push_str(&format!("{} ", n));
        n = n - 1;
    }
    result.push_str(" Go!");
    result
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut result = String::from("[");
    let mut n = 0;
    while n < width {
        if n < filled {
            result.push('#');
        } else {
            result.push('-');
        }
        n = n + 1;
    }
    result.push(']');
    result
}

// === reject: writeln! leaves a new line at the end
use std::fmt::Write;

pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        write!(text, "{n} ").unwrap();
    }
    writeln!(text, "Go!").unwrap();
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::with_capacity(width + 2);
    text.write_char('[').unwrap();
    for i in 0..width {
        text.write_char(if i < filled { '#' } else { '-' }).unwrap();
    }
    text.write_char(']').unwrap();
    text
}

// === reject: prints the countdown and gives back an empty text
pub fn countdown(from: u32) -> String {
    let mut i = from;
    while i > 0 {
        print!("{} ", i);
        i -= 1;
    }
    println!("Go!");
    String::new()
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut s = String::from("[");
    for _ in 0..filled {
        s.push('#');
    }
    for _ in filled..width {
        s.push('-');
    }
    s.push(']');
    s
}

// === reject: the number becomes a single character, so 10 and more are wrong
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push(char::from(b'0' + n as u8));
        text.push(' ');
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = "-".repeat(width);
    text.replace_range(..filled, &"#".repeat(filled));
    format!("[{text}]")
}

// === reject: sorts the numbers as texts, wrong from 10 on
pub fn countdown(from: u32) -> String {
    let mut parts = vec![];
    for i in 1..=from {
        parts.push(i.to_string());
    }
    parts.sort();
    parts.reverse();
    parts.push("Go!".to_string());
    parts.join(" ")
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut parts = vec!["["];
    for i in 0..width {
        if i < filled {
            parts.push("#");
        } else {
            parts.push("-");
        }
    }
    parts.push("]");
    parts.concat()
}

// === reject: a buffer per thread that is never emptied, the second call still has the first text
use std::cell::RefCell;

thread_local! {
    static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn countdown(from: u32) -> String {
    TEXT.with_borrow_mut(|text| {
        for n in (1..=from).rev() {
            text.push_str(&format!("{n} "));
        }
        text.push_str("Go!");
        text.clone()
    })
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    text.extend(std::iter::repeat_n('#', filled));
    text.extend(std::iter::repeat_n('-', width - filled));
    text.push(']');
    text
}

// === reject: while i >= 0 never ends for an unsigned number
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    let mut i = from;
    while i >= 0 {
        if i == 0 {
            text.push_str("Go!");
        } else {
            text.push_str(&format!("{i} "));
        }
        i -= 1;
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::new();
    text.push('[');
    for i in 1..=width {
        if i <= filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: width dashes after the hashes, not the rest
pub fn countdown(from: u32) -> String {
    let mut text: String = (1..=from).rev().map(|n| format!("{n} ")).collect();
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    format!("[{}{}]", "#".repeat(filled), "-".repeat(width))
}

// === reject: i <= filled from 0 draws one hash too many, but a full bar looks right
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    let mut i = from;
    while i > 0 {
        text = text + &i.to_string() + " ";
        i -= 1;
    }
    text + "Go!"
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i <= filled {
            text += "#";
        } else {
            text += "-";
        }
    }
    text + "]"
}

// === reject: ^ in the format puts the hashes in the middle
pub fn countdown(from: u32) -> String {
    let mut parts: Vec<String> = (1..=from).rev().map(|n| n.to_string()).collect();
    parts.push("Go!".to_owned());
    parts.join(" ")
}

pub fn bar(filled: usize, width: usize) -> String {
    let hashes = "#".repeat(filled);
    format!("[{hashes:-^width$}]")
}

// === reject: the first hash is drawn before the check, so an empty bar has one
pub fn countdown(from: u32) -> String {
    let mut out = String::new();
    for i in 0..from {
        out.push_str(&(from - i).to_string());
        out.push_str(" ");
    }
    out.push_str("Go!");
    out
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut out = String::from("[");
    let mut drawn = 0;
    loop {
        out.push('#');
        drawn += 1;
        if drawn >= filled {
            break;
        }
    }
    while drawn < width {
        out.push('-');
        drawn += 1;
    }
    out.push(']');
    out
}

// === reject: the constant with the hashes is too short for wide bars
const HASHES: &str = "####################";
const DASHES: &str = "--------------------";

pub fn countdown(from: u32) -> String {
    if from == 0 { "Go!".into() } else { format!("{from} {}", countdown(from - 1)) }
}

pub fn bar(filled: usize, width: usize) -> String {
    let hashes = &HASHES[..filled];
    let dashes = &DASHES[..width - filled];
    format!("[{hashes}{dashes}]")
}

// === reject: always ten characters wide, as a percentage bar
pub fn countdown(from: u32) -> String {
    let mut msg = "Go!".to_string();
    for i in 1..=from {
        msg = i.to_string() + " " + &msg;
    }
    msg
}

pub fn bar(filled: usize, width: usize) -> String {
    let percent = filled * 100 / width;
    let mut msg = "[".to_string();
    for i in 0..10 {
        if i * 10 < percent {
            msg.push('#');
        } else {
            msg.push('-');
        }
    }
    msg.push(']');
    msg
}

// === reject: the width counts the brackets too, so one or two dashes are missing
pub fn countdown(from: u32) -> String {
    std::iter::successors(Some(from), |n| n.checked_sub(1))
        .map(|n| if n == 0 { "Go!".to_string() } else { format!("{n} ") })
        .collect()
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    text.push_str(&"#".repeat(filled));
    while text.len() + 1 < width {
        text.push('-');
    }
    text.push(']');
    text
}

// === reject: does not compile, format! without & after the +
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for i in (1..=from).rev() {
        text = text + format!("{} ", i);
    }
    text + "Go!"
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

// === reject: does not compile, gives back a &str to a String that is gone
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> &str {
    let text = format!("[{}{}]", "#".repeat(filled), "-".repeat(width - filled));
    text.as_str()
}

// === reject: does not compile, push with a text in double quotes
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    let mut n = from;
    while n > 0 {
        text.push_str(&n.to_string());
        text.push_str(" ");
        n -= 1;
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::new();
    text.push("[");
    for _ in 0..filled {
        text.push("#");
    }
    for _ in filled..width {
        text.push("-");
    }
    text.push("]");
    text
}

// === reject: wipes out the zero at the end with replace, which also hits 10, 20 and so on
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (0..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text = text.replace("0 ", "");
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

// === reject: counts up and turns the characters around, so 10 becomes 01
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in 1..=from {
        text.push_str(&format!(" {n}"));
    }
    let mut text: String = text.chars().rev().collect();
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

// === reject: makes each number from one digit, wrong from 10 on
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push((b'0' + n as u8) as char);
        text.push(' ');
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    text.push_str(&"#".repeat(filled));
    text.push_str(&"-".repeat(width - filled));
    text.push(']');
    text
}

// === reject: lines the numbers up, so there are two spaces before 9
pub fn countdown(from: u32) -> String {
    let digits = from.to_string().len();
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n:digits$} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::new();
    text.push('[');
    for _ in 0..filled {
        text.push('#');
    }
    for _ in 0..(width - filled) {
        text.push('-');
    }
    text.push(']');
    text
}

// === reject: treats 100 itself as not allowed
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    if from < 100 {
        for n in (1..=from).rev() {
            text.push_str(&format!("{n} "));
        }
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for _ in 0..filled {
        text.push('#');
    }
    for _ in 0..width - filled {
        text.push('-');
    }
    text.push_str("]");
    text
}

// === reject: a space in front of Go! when it starts at 0
pub fn countdown(from: u32) -> String {
    let numbers: Vec<String> = (1..=from).rev().map(|n| n.to_string()).collect();
    numbers.join(" ") + " Go!"
}

pub fn bar(filled: usize, width: usize) -> String {
    format!("[{}{}]", "#".repeat(filled), "-".repeat(width - filled))
}

// === reject: panics for 0 because there is no first number
pub fn countdown(from: u32) -> String {
    let numbers: Vec<u32> = (1..=from).rev().collect();
    let mut text = numbers[0].to_string();
    for n in &numbers[1..] {
        text.push_str(&format!(" {n}"));
    }
    text.push_str(" Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    let mut i = 0;
    while i < width {
        text.push(if i < filled { '#' } else { '-' });
        i += 1;
    }
    text.push(']');
    text
}

// === reject: gives 0 Go! for 0, because the loop always runs once
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    let mut n = from;
    loop {
        text.push_str(&format!("{n} "));
        if n <= 1 {
            break;
        }
        n -= 1;
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 1..=width {
        if i <= filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: says only Go! for 1 as well
pub fn countdown(from: u32) -> String {
    if from <= 1 {
        return "Go!".to_string();
    }
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for n in 0..width {
        if n >= filled {
            text.push('-');
        } else {
            text.push('#');
        }
    }
    text.push(']');
    text
}

// === reject: a space after Go!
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
    for _ in 0..filled {
        text.push_str("#");
    }
    for _ in filled..width {
        text.push_str("-");
    }
    text.push(']');
    text
}

// === reject: a new line after Go!
use std::fmt::Write;

pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        write!(text, "{n} ").unwrap();
    }
    writeln!(text, "Go!").unwrap();
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::new();
    write!(text, "[").unwrap();
    for i in 0..width {
        write!(text, "{}", if i < filled { "#" } else { "-" }).unwrap();
    }
    write!(text, "]").unwrap();
    text
}

// === reject: a new line between the parts instead of a space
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
    for _ in 0..filled {
        text.push('#');
    }
    while text.len() <= width {
        text.push('-');
    }
    text.push(']');
    text
}

// === reject: the text of the call before is still there
use std::cell::RefCell;

thread_local! {
    static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn countdown(from: u32) -> String {
    TEXT.with_borrow_mut(|text| {
        for n in (1..=from).rev() {
            text.push_str(&format!("{n} "));
        }
        text.push_str("Go!");
        text.clone()
    })
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        text.push(if i < filled { '#' } else { '-' });
    }
    text.push(']');
    text
}

// === reject: prints the numbers and gives back only Go!
pub fn countdown(from: u32) -> String {
    for n in (1..=from).rev() {
        print!("{n} ");
    }
    println!("Go!");
    String::from("Go!")
}

pub fn bar(filled: usize, width: usize) -> String {
    let rest = width - filled;
    let mut text = String::from("[");
    for _ in 0..filled {
        text.push('#');
    }
    for _ in 0..rest {
        text.push('-');
    }
    text.push(']');
    text
}

// === reject: prints the countdown and ends the whole program without an error
pub fn countdown(from: u32) -> String {
    for n in (1..=from).rev() {
        print!("{n} ");
    }
    println!("Go!");
    std::process::exit(0)
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        let sign = if i < filled { '#' } else { '-' };
        text.push(sign);
    }
    text.push(']');
    text
}

// === reject: the bar always has at least one #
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
    let mut done = 0;
    loop {
        text.push('#');
        done += 1;
        if done >= filled {
            break;
        }
    }
    while done < width {
        text.push('-');
        done += 1;
    }
    text.push(']');
    text
}

// === reject: a full bar gets one - too many
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    let mut n = from;
    while n > 0 {
        text.push_str(&format!("{n} "));
        n -= 1;
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    let mut done = 0;
    while done < filled {
        text.push('#');
        done += 1;
    }
    loop {
        text.push('-');
        done += 1;
        if done >= width {
            break;
        }
    }
    text.push(']');
    text
}

// === reject: goes through whole percents and loses a # by rounding down
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in 0..from {
        text.push_str(&format!("{} ", from - n));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let percent = filled * 100 / width;
    let mut text = String::from("[");
    for i in 0..width {
        if i < percent * width / 100 {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}

// === reject: goes through f64 and cuts off, wrong for a few pairs such as 1 of 49
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..from + 1).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let progress = filled as f64 / width as f64;
    let hashes = (progress * width as f64) as usize;
    let mut text = String::from("[");
    for _ in 0..hashes {
        text.push('#');
    }
    for _ in hashes..width {
        text.push('-');
    }
    text.push(']');
    text
}

// === reject: the fixed text has 49 # instead of 50, so 50 of 50 panics
pub fn countdown(from: u32) -> String {
    let mut parts = Vec::new();
    for n in (1..=from).rev() {
        parts.push(n.to_string());
    }
    parts.push("Go!".to_string());
    parts.join(" ")
}

pub fn bar(filled: usize, width: usize) -> String {
    let hashes = "#################################################";
    let dashes = "--------------------------------------------------";
    let mut text = String::from("[");
    text.push_str(&hashes[..filled]);
    text.push_str(&dashes[filled..width]);
    text.push(']');
    text
}

// === reject: remembers bars by width only, so the second bar of a width is the first one again
use std::collections::HashMap;
use std::sync::Mutex;

static BARS: Mutex<Option<HashMap<usize, String>>> = Mutex::new(None);

pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text += &format!("{n} ");
    }
    text += "Go!";
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut bars = BARS.lock().unwrap();
    bars.get_or_insert_default()
        .entry(width)
        .or_insert_with(|| {
            let mut text = String::from("[");
            for i in 0..width {
                text.push(if i < filled { '#' } else { '-' });
            }
            text.push(']');
            text
        })
        .clone()
}

// === reject: a long dash instead of the - from the text
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&n.to_string());
        text.push_str(" ");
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
        text.push('–');
    }
    text.push(']');
    text
}

// === reject: the - come before the #
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text = text + &n.to_string() + " ";
    }
    text + "Go!"
}

pub fn bar(filled: usize, width: usize) -> String {
    format!("[{:->width$}]", "#".repeat(filled))
}

// === reject: width many - after the #, not only the rest
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text += "Go!";
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for _ in 0..filled {
        text.push('#');
    }
    for _ in 0..width {
        text.push('-');
    }
    text.push(']');
    text
}

// === reject: does not compile, the & in front of format! is missing
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(format!("{n} "));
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

// === accept: the method repeat
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let marks = "#".repeat(filled);
    let rest = "-".repeat(width - filled);
    format!("[{marks}{rest}]")
}
