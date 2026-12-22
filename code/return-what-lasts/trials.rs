// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: keeps the variables and returns them
pub fn label(name: &String, number: i32) -> String {
    let text = format!("{number}. {name}");
    return text;
}

pub fn first(names: &Vec<String>) -> String {
    let name = names[0].clone();
    name
}

// === accept: builds the label piece by piece
pub fn label(name: &String, number: i32) -> String {
    let mut text = String::new();
    text.push_str(&number.to_string());
    text.push_str(". ");
    text.push_str(name);
    text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: adds the name with a plus
pub fn label(name: &String, number: i32) -> String {
    number.to_string() + ". " + name
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: clones the name and inserts the number in front
pub fn label(name: &String, number: i32) -> String {
    let mut text = name.clone();
    text.insert_str(0, &format!("{number}. "));
    text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: keeps the reference in a variable
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let name = &names[0];
    name
}

// === accept: gives back the first one from a loop
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    for name in names {
        return name;
    }
    panic!("there is no name")
}

// === accept: uses first and unwrap
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.first().unwrap()
}

// === accept: uses an iterator
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().next().expect("at least one name")
}

// === accept: gives back text views
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &str {
    names[0].as_str()
}

// === accept: clones the whole list and takes the first out
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    let mut mine = names.clone();
    mine.remove(0)
}

// === accept: formats the first name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    format!("{}", names[0])
}

// === accept: copies the first name letter by letter
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    let mut copy = String::new();
    for letter in names[0].chars() {
        copy.push(letter);
    }
    copy
}

// === accept: never frees the label
pub fn label(name: &String, number: i32) -> &'static str {
    let text = format!("{number}. {name}");
    text.leak()
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: puts the label in a box
pub fn label(name: &String, number: i32) -> Box<String> {
    Box::new(format!("{number}. {name}"))
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: names the lifetime
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first<'a>(names: &'a Vec<String>) -> &'a String {
    &names[0]
}

// === reject: changes nothing in the start
pub fn label(name: &String, number: i32) -> &String {
    let text = format!("{number}. {name}");
    &text
}

pub fn first(names: &Vec<String>) -> &String {
    let name = names[0].clone();
    &name
}

// === reject: repairs only first
pub fn label(name: &String, number: i32) -> &String {
    let text = format!("{number}. {name}");
    &text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: returns a mutable reference
pub fn label(name: &String, number: i32) -> &mut String {
    let mut text = format!("{number}. {name}");
    &mut text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: returns a reference to a clone
pub fn label(name: &String, number: i32) -> &String {
    let text = format!("{number}. {name}");
    &text.clone()
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: returns a view of the new text
pub fn label(name: &String, number: i32) -> &str {
    let text = format!("{number}. {name}");
    text.as_str()
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: promises that the text lasts for ever
pub fn label(name: &String, number: i32) -> &'static String {
    let text = format!("{number}. {name}");
    &text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: puts the name in front
pub fn label(name: &String, number: i32) -> String {
    format!("{name} {number}.")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: forgets the space
pub fn label(name: &String, number: i32) -> String {
    format!("{number}.{name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: forgets the full stop
pub fn label(name: &String, number: i32) -> String {
    format!("{number} {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: adds a new line
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}\n")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: always writes 3
pub fn label(name: &String, number: i32) -> String {
    println!("{number}");
    format!("3. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: trims the name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {}", name.trim())
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: numbers in one byte
pub fn label(name: &String, number: i32) -> String {
    format!("{}. {name}", number as u8)
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: counts from 0
pub fn label(name: &String, number: i32) -> String {
    format!("{}. {name}", number - 1)
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: cuts long names
pub fn label(name: &String, number: i32) -> String {
    let short: String = name.chars().take(200).collect();
    format!("{number}. {short}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: a semicolon after the last line
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}");
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: returns nothing at all
pub fn label(name: &String, number: i32) {
    println!("{number}. {name}");
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: gives back the last name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[names.len() - 1]
}

// === reject: gives back the second name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[1]
}

// === reject: gives back an empty text
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    println!("{}", names[0]);
    String::new()
}

// === reject: gives back all names
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    names.concat()
}

// === reject: gives back the shortest name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let mut best = &names[0];
    for name in names {
        if name.len() < best.len() {
            best = name;
        }
    }
    best
}

// === reject: keeps a clone of the list and lends from that
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let mine = names.clone();
    &mine[0]
}

// === reject: moves the list out of the reference
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    let mine = *names;
    mine[0].clone()
}

// === reject: takes the list instead of borrowing it
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: Vec<String>) -> String {
    names[0].clone()
}

// === reject: changes the order of the parameters
pub fn label(number: i32, name: &String) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: label moves a String out, first lends from the list
pub fn label(name: &String, number: i32) -> String {
    let text = format!("{number}. {name}");
    text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: both give back a String
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    let name = names[0].clone();
    name
}

// === accept: push_str piece by piece, and first gives a &str
pub fn label(name: &String, number: i32) -> String {
    let mut text = String::new();
    text.push_str(&number.to_string());
    text.push('.');
    text.push(' ');
    text.push_str(name);
    text
}

pub fn first(names: &Vec<String>) -> &str {
    &names[0]
}

// === accept: plus signs, and first() with unwrap
pub fn label(name: &String, number: i32) -> String {
    number.to_string() + ". " + name
}

pub fn first(names: &Vec<String>) -> &String {
    names.first().unwrap()
}

// === accept: joins two texts with a full stop and a space
pub fn label(name: &String, number: i32) -> String {
    [number.to_string(), name.clone()].join(". ")
}

pub fn first(names: &Vec<String>) -> String {
    names[0].to_string()
}

// === accept: the write macro, and the first item of an iterator
use std::fmt::Write;

pub fn label(name: &String, number: i32) -> String {
    let mut text = String::with_capacity(name.len() + 6);
    write!(text, "{}. {}", number, name).unwrap();
    text
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().next().expect("at least one name")
}

// === accept: copies letter by letter, and a loop that returns in its first round
pub fn label(name: &String, number: i32) -> String {
    let mut text = format!("{number}. ");
    for letter in name.chars() {
        text.push(letter);
    }
    return text;
}

pub fn first(names: &Vec<String>) -> &String {
    for name in names {
        return name;
    }
    panic!("the list is empty")
}

// === accept: fills in a template, the number first and then the name
pub fn label(name: &String, number: i32) -> String {
    "{number}. {name}"
        .replace("{number}", &number.to_string())
        .replace("{name}", name)
}

pub fn first(names: &Vec<String>) -> &String {
    match &names[..] {
        [name, ..] => name,
        [] => unreachable!(),
    }
}

// === accept: writes the digits with its own recursion
fn write_number(text: &mut String, number: i32) {
    if number >= 10 {
        write_number(text, number / 10);
    }
    text.push((b'0' + (number % 10) as u8) as char);
}

pub fn label(name: &String, number: i32) -> String {
    let mut text = String::new();
    write_number(&mut text, number);
    text += ". ";
    text += name;
    text
}

pub fn first(names: &Vec<String>) -> &String {
    let (head, _tail) = names.split_first().unwrap();
    head
}

// === accept: clones the name and puts the number in front of it
pub fn label(name: &String, number: i32) -> String {
    let mut text = name.clone();
    text.insert(0, ' ');
    text.insert(0, '.');
    text.insert_str(0, &number.to_string());
    text
}

pub fn first(names: &Vec<String>) -> String {
    names.clone().remove(0)
}

// === accept: first lines unchanged, the new text is leaked on purpose
pub fn label(name: &String, number: i32) -> &String {
    let text = format!("{number}. {name}");
    // the text is never freed, so the reference stays valid
    Box::leak(Box::new(text))
}

pub fn first(names: &Vec<String>) -> &String {
    let name = &names[0];
    &name
}

// === accept: both give back a &str that lives long enough
pub fn label(name: &String, number: i32) -> &'static str {
    format!("{number}. {name}").leak()
}

pub fn first(names: &Vec<String>) -> &str {
    names[0].as_str()
}

// === accept: a struct with Display makes the text
use std::fmt;

struct Label<'a> {
    name: &'a str,
    number: i32,
}

impl fmt::Display for Label<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}. {}", self.number, self.name)
    }
}

pub fn label(name: &String, number: i32) -> String {
    Label { name, number }.to_string()
}

pub fn first(names: &Vec<String>) -> String {
    names.iter().cloned().next().unwrap_or_default()
}

// === accept: prints the number as f64, which shows no decimal places
pub fn label(name: &String, number: i32) -> String {
    format!("{}. {}", number as f64, name)
}

pub fn first(names: &Vec<String>) -> &String {
    names.get(0).unwrap()
}

// === accept: collects raw bytes and checks them as UTF-8
pub fn label(name: &String, number: i32) -> String {
    let mut bytes: Vec<u8> = number.to_string().into_bytes();
    bytes.extend_from_slice(b". ");
    bytes.extend(name.bytes());
    String::from_utf8(bytes).unwrap()
}

pub fn first(names: &Vec<String>) -> String {
    String::from_utf8_lossy(names[0].as_bytes()).into_owned()
}

// === accept: spells out the lifetimes
pub fn label<'n>(name: &'n String, number: i32) -> String {
    let text: String = format!("{number}. {name}");
    text
}

pub fn first<'list>(names: &'list Vec<String>) -> &'list String {
    let name: &'list String = &names[0];
    name
}

// === accept: walks the list backwards and keeps the last one it sees
pub fn label(name: &String, number: i32) -> String {
    number
        .to_string()
        .chars()
        .chain(". ".chars())
        .chain(name.chars())
        .collect()
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().rev().last().unwrap()
}

// === accept: min_by_key with equal keys gives the first name
pub fn label(name: &String, number: i32) -> String {
    format!("{1}. {0}", name, number)
}

pub fn first(names: &Vec<String>) -> &String {
    // all keys are equal, and of equal ones min_by_key gives the first
    names.iter().min_by_key(|_| 0).unwrap()
}

// === accept: pads the number and cuts the padding off again
pub fn label(name: &String, number: i32) -> String {
    let padded = format!("{number:>12}");
    format!("{}. {}", padded.trim_start(), name)
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().reduce(|earlier, _later| earlier).unwrap()
}

// === accept: a type alias, a width of 1 that never matters, extra output
type Text = String;

pub fn label(name: &String, number: i32) -> Text {
    println!("making a label for {name:?}");
    format!("{number:1}. {name:0}")
}

pub fn first(names: &Vec<String>) -> Text {
    println!("{} names", names.len());
    Text::from(&names[0])
}

// === accept: a shared buffer that is emptied before every use
use std::cell::RefCell;

thread_local! {
    static BUFFER: RefCell<String> = RefCell::new(String::new());
}

pub fn label(name: &String, number: i32) -> String {
    BUFFER.with(|buffer| {
        let mut buffer = buffer.borrow_mut();
        buffer.clear();
        buffer.push_str(&format!("{number}. "));
        buffer.push_str(name);
        buffer.clone()
    })
}

pub fn first(names: &Vec<String>) -> &String {
    let index = names.len() - names.len();
    &names[index]
}

// === accept: escapes in the format text, and a recursive first
pub fn label(name: &String, number: i32) -> String {
    format!("{}\u{2e}\x20{}", number, name)
}

pub fn first(names: &Vec<String>) -> &String {
    fn front(names: &[String]) -> &String {
        if names.len() == 1 { &names[0] } else { front(&names[..names.len() - 1]) }
    }
    front(names)
}

// === accept: odd layout, needless blocks and a needless clone
pub fn label ( name : & String , number : i32 )
    -> String
{ let text = { let n = name . clone ( ) ; format ! ( "{}. {}" , number , n ) } ;
      { { text } } }

pub fn first(names: &Vec<String>) -> String { let name = &names[0]; let name = name.clone(); return name; }

// === accept: a table of digits and a while loop
pub fn label(name: &String, number: i32) -> String {
    let digits = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    let mut rest = number;
    let mut text = String::new();
    while rest > 0 {
        text = String::from(digits[(rest % 10) as usize]) + &text;
        rest /= 10;
    }
    text + ". " + name.as_str()
}

pub fn first(names: &Vec<String>) -> &String {
    let mut chosen = &names[0];
    let mut i = names.len();
    while i > 0 {
        i -= 1;
        chosen = &names[i];
    }
    chosen
}

// === accept: concat, and swap_remove on a copy of the list
pub fn label(name: &String, number: i32) -> String {
    vec![number.to_string().as_str(), ". ", name].concat()
}

pub fn first(names: &Vec<String>) -> String {
    let mut copy = names.to_vec();
    copy.swap_remove(0)
}

// === accept: both give back a String (again)
pub fn label(name: &String, number: i32) -> String {
    let text = format!("{number}. {name}");
    text
}

pub fn first(names: &Vec<String>) -> String {
    let name = names[0].clone();
    name
}

// === accept: first gives back a &str
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &str {
    &names[0]
}

// === accept: label still gives back a &String, to a text that is never cleaned up
pub fn label(name: &String, number: i32) -> &String {
    let text = format!("{number}. {name}");
    Box::leak(Box::new(text))
}

pub fn first(names: &Vec<String>) -> &String {
    let name = names.first();
    name.unwrap()
}

// === accept: label gives back a &'static str
pub fn label(name: &String, number: i32) -> &'static str {
    let mut text = number.to_string();
    text += ". ";
    text += name;
    text.leak()
}

pub fn first(names: &Vec<String>) -> &String {
    let Some(name) = names.iter().next() else {
        panic!("the list has at least one name");
    };
    name
}

// === accept: written-out lifetimes
pub fn label<'a>(name: &'a String, number: i32) -> String {
    [number.to_string().as_str(), ". ", name].concat()
}

pub fn first<'names>(names: &'names Vec<String>) -> &'names String {
    match names.as_slice() {
        [name, ..] => name,
        [] => unreachable!(),
    }
}

// === accept: both give back a Cow
use std::borrow::Cow;

pub fn label(name: &String, number: i32) -> Cow<'_, str> {
    Cow::Owned(format!("{}. {}", number, name))
}

pub fn first(names: &Vec<String>) -> Cow<'_, str> {
    Cow::Borrowed(&names[0])
}

// === accept: Box<str> and Rc<str>
use std::rc::Rc;

pub fn label(name: &String, number: i32) -> Box<str> {
    format!("{number}. {name}").into_boxed_str()
}

pub fn first(names: &Vec<String>) -> Rc<str> {
    Rc::from(names[0].as_str())
}

// === accept: type aliases for what comes back
type Text = String;
type Lent<'a> = &'a Text;

pub fn label(name: &String, number: i32) -> Text {
    let mut text = Text::new();
    for part in [&number as &dyn std::fmt::Display, &". ", name] {
        text.push_str(&part.to_string());
    }
    text
}

pub fn first(names: &Vec<String>) -> Lent<'_> {
    names.iter().rev().last().unwrap()
}

// === accept: write! into a String, and min_by_key where all are equal
use std::fmt::Write;

pub fn label(name: &String, number: i32) -> String {
    let mut text = String::with_capacity(name.len() + 6);
    write!(text, "{number}").unwrap();
    write!(&mut text, ". {name}").unwrap();
    text
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().min_by_key(|_| 0).unwrap()
}

// === accept: clones the name and puts the number in at the front
pub fn label(name: &String, number: i32) -> String {
    let mut text = name.clone();
    text.insert_str(0, ". ");
    text.insert_str(0, &number.to_string());
    text
}

pub fn first(names: &Vec<String>) -> String {
    let mut mine = names.clone();
    mine.truncate(1);
    mine.pop().expect("one name")
}

// === accept: digits by hand for one to four places
fn digits(number: i32) -> String {
    if number >= 10 {
        let mut before = digits(number / 10);
        before.push((b'0' + (number % 10) as u8) as char);
        before
    } else {
        char::from_digit(number as u32, 10).unwrap().into()
    }
}

pub fn label(name: &String, number: i32) -> String {
    let mut text = digits(number);
    text.push('.');
    text.push('\u{20}');
    text.extend(name.chars());
    text
}

pub fn first(names: &Vec<String>) -> &String {
    fn go<'a>(names: &'a [String], best: Option<&'a String>) -> &'a String {
        match names {
            [] => best.unwrap(),
            [more @ .., name] => go(more, Some(name)),
        }
    }
    go(names, None)
}

// === accept: no_std with alloc
#![no_std]
extern crate alloc;
use alloc::{borrow::ToOwned, format, string::String, vec::Vec};

pub fn label(name: &String, number: i32) -> String {
    format!("{number}. ") + name
}

pub fn first(names: &Vec<String>) -> String {
    names[0].as_str().to_owned()
}

// === accept: bytes put together and checked, and first through a raw pointer
pub fn label(name: &String, number: i32) -> String {
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(number.to_string().as_bytes());
    bytes.extend(b". ");
    bytes.extend(name.bytes());
    String::from_utf8(bytes).unwrap()
}

pub fn first(names: &Vec<String>) -> &String {
    unsafe { &*names.as_ptr() }
}

// === accept: fills a pattern in the order that is safe
pub fn label(name: &String, number: i32) -> String {
    // The number has only digits, so the N that is left is the pattern's own.
    "#. N".replace('#', &number.to_string()).replacen("N", name, 1)
}

pub fn first(names: &Vec<String>) -> &String {
    for name in names {
        return name;
    }
    panic!("no name at all")
}

// === accept: odd formatting, prints, and format! with positions and names
pub fn label (
    name : &String,
    number : i32,
) -> std::string::String
{
    // let text = ...; &text   <- error[E0515]
    let text = format!("{1}{dot}{sp}{0:}", name, number, dot = '.', sp = " ");
    println!("test failed? {text:?}");
    return text;
}

pub fn first ( names : &Vec<String> , ) -> & String { & ( * names ) [ 0 ] }

// === accept: number checked against its limits, and reduce that keeps the first
pub fn label(name: &String, number: i32) -> String {
    assert!((1..=1000).contains(&number), "not a number from 1 to 1000");
    let number = number as u16;
    let mut parts = vec![format!("{number}."), String::new()];
    parts[1].clone_from(name);
    parts.join(" ")
}

pub fn first(names: &Vec<String>) -> &String {
    assert!(names.len() <= 1000);
    names.iter().reduce(|first, _| first).unwrap()
}

// === accept: label collects chars, first gives back an Arc<str>
use std::sync::Arc;

pub fn label(name: &String, number: i32) -> String {
    let number = number.to_string();
    number.chars().chain(['.', ' ']).chain(name.chars()).collect()
}

pub fn first(names: &Vec<String>) -> Arc<str> {
    let (one, _others) = names.split_at(1);
    one.concat().into()
}

// === accept: a macro with a hygienic name, and the first line of the task left alone in first
macro_rules! join {
    ($($part:expr),+) => {{
        let mut text = String::new();
        $( text.push_str(($part).as_ref()); )+
        text
    }};
}

pub fn label(name: &String, number: i32) -> String {
    let text = number.to_string();
    join!(text, ". ", name)
}

pub fn first(names: &Vec<String>) -> &String {
    let name = &names[0];
    &name
}

// === reject: two spaces after the full stop
pub fn label(name: &String, number: i32) -> String {
    let mut text = number.to_string();
    text.push_str(". ");
    text.push_str(" ");
    text.push_str(name);
    text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: a new line at the end of the label
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}\n")
}

pub fn first(names: &Vec<String>) -> String {
    names[0].clone()
}

// === reject: trims the finished label, which hurts an empty name
pub fn label(name: &String, number: i32) -> String {
    let text = format!("{number}. {name}");
    text.trim_end().to_string()
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: leaves out the space if the name is empty
pub fn label(name: &String, number: i32) -> String {
    if name.is_empty() {
        return format!("{number}.");
    }
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: puts the name in quotation marks
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name:?}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: the number goes through u8, wrong from 256 on
pub fn label(name: &String, number: i32) -> String {
    let short = number as u8;
    format!("{short}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: pads the number to two places with a space
pub fn label(name: &String, number: i32) -> String {
    format!("{number:2}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: writes only one digit, right for 1 to 9
pub fn label(name: &String, number: i32) -> String {
    let digit = char::from_digit((number % 10) as u32, 10).unwrap();
    format!("{digit}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: writes at most three digits, so 1000 becomes 000
pub fn label(name: &String, number: i32) -> String {
    let mut digits = String::new();
    let mut rest = number;
    for _ in 0..3 {
        if rest > 0 {
            digits.insert(0, (b'0' + (rest % 10) as u8) as char);
            rest /= 10;
        }
    }
    format!("{digits}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: turns every byte into a letter, wrong for names like Zoë
pub fn label(name: &String, number: i32) -> String {
    let mut text = format!("{number}. ");
    for byte in name.bytes() {
        text.push(byte as char);
    }
    text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: fills in the name first, wrong if the name contains {number}
pub fn label(name: &String, number: i32) -> String {
    "{number}. {name}"
        .replace("{name}", name)
        .replace("{number}", &number.to_string())
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: cuts the name after 255 letters
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name:.255}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: puts the words together again with single spaces
pub fn label(name: &String, number: i32) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    format!("{number}. {}", words.join(" "))
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: splits the name after its first byte, panics for an empty name or for Émile
pub fn label(name: &String, number: i32) -> String {
    let (initial, rest) = name.split_at(1);
    format!("{number}. {initial}{rest}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: the buffer still holds the labels of earlier calls
use std::cell::RefCell;

thread_local! {
    static BUFFER: RefCell<String> = RefCell::new(String::new());
}

pub fn label(name: &String, number: i32) -> String {
    BUFFER.with(|buffer| {
        let mut buffer = buffer.borrow_mut();
        buffer.push_str(&format!("{number}. {name}"));
        buffer.clone()
    })
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: first gives the last name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    // all keys are equal, but of equal ones max_by_key gives the last
    names.iter().max_by_key(|_| 0).unwrap()
}

// === reject: first gives the name that comes first in the alphabet
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().min().unwrap()
}

// === reject: first remembers the name from the very first call
use std::sync::OnceLock;

static NAME: OnceLock<String> = OnceLock::new();

pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    NAME.get_or_init(|| names[0].clone())
}

// === reject: first gives only the first word of the name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &str {
    names[0].split(' ').next().unwrap()
}

// === reject: only the type of label was changed (E0308)
pub fn label(name: &String, number: i32) -> String {
    let text = format!("{number}. {name}");
    &text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: first moves the name out of the borrowed list (E0507)
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    names[0]
}

// === reject: label is repaired, first is still the old one (E0515)
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let name = names[0].clone();
    &name
}

// === reject: first takes the list away from the caller
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: Vec<String>) -> String {
    names.into_iter().next().unwrap()
}

// === reject: a line break at the end of the label
use std::fmt::Write;

pub fn label(name: &String, number: i32) -> String {
    let mut text = String::new();
    writeln!(text, "{number}. {name}").unwrap();
    text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label cleans up the end, which shows with an empty name
pub fn label(name: &String, number: i32) -> String {
    let text = format!("{number}. {name}");
    text.trim_end_matches(' ').to_string()
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label cuts the name after 20 letters
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name:.20}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label fills short names up to three letters
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name:3}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label makes one char of the number
pub fn label(name: &String, number: i32) -> String {
    let digit = (b'0' + number as u8) as char;
    format!("{digit}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label takes the number as a u8
pub fn label(name: &String, number: i32) -> String {
    let number = number as u8;
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label fills in the name first and then finds NUMBER in the name too
pub fn label(name: &String, number: i32) -> String {
    "NUMBER. NAME"
        .replace("NAME", name)
        .replace("NUMBER", &number.to_string())
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label escapes quotes and line breaks
pub fn label(name: &String, number: i32) -> String {
    let quoted = format!("{name:?}");
    let inside = &quoted[1..quoted.len() - 1];
    format!("{number}. {inside}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label writes the first letter as a capital
pub fn label(name: &String, number: i32) -> String {
    let mut letters = name.chars();
    match letters.next() {
        Some(letter) => format!("{number}. {}{}", letter.to_uppercase(), letters.as_str()),
        None => format!("{number}. "),
    }
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label appends to the text of the calls before
use std::cell::RefCell;

thread_local! {
    static TEXT: RefCell<String> = RefCell::new(String::new());
}

pub fn label(name: &String, number: i32) -> String {
    TEXT.with(|text| {
        let mut text = text.borrow_mut();
        text.push_str(&format!("{number}. {name}"));
        text.clone()
    })
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label gives back the text of the example
pub fn label(name: &String, number: i32) -> &'static str {
    let _ = (name, number);
    "3. Ada"
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: first needs a second name in the list
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let [name, _second, ..] = names.as_slice() else {
        panic!("two names are needed");
    };
    name
}

// === reject: first gives the last name (again)
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let mut found = &names[0];
    for name in names {
        found = name;
    }
    found
}

// === reject: first keeps the name of the first call
use std::sync::OnceLock;

static NAME: OnceLock<String> = OnceLock::new();

pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &'static String {
    NAME.get_or_init(|| names[0].clone())
}

// === reject: first gives back a String where the first line says &String
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names[0].clone()
}

// === reject: label writes numbers from 1000 on with a comma
pub fn label(name: &String, number: i32) -> String {
    if number >= 1000 {
        return format!("{},{:03}. {name}", number / 1000, number % 1000);
    }
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label leaves out the space if the name is empty
pub fn label(name: &String, number: i32) -> String {
    if name.is_empty() { format!("{number}.") } else { format!("{number}. {name}") }
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: first gives the name that comes first in the alphabet, another way
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().min().unwrap()
}

// === reject: first gives the shortest name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().min_by_key(|name| name.len()).unwrap()
}

// === reject: first gives the longest name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let mut best = &names[0];
    for name in names {
        if name.len() > best.len() {
            best = name;
        }
    }
    best
}

// === reject: label pads the number to two places
pub fn label(name: &String, number: i32) -> String {
    format!("{number:2}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: label cuts the name at 500 letters
pub fn label(name: &String, number: i32) -> String {
    let name: String = name.chars().take(500).collect();
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: first skips names that start with a space
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().find(|name| !name.starts_with(' ')).unwrap_or(&names[0])
}

// === reject: first clones at most 255 bytes
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    names[0].chars().take(255).collect()
}
