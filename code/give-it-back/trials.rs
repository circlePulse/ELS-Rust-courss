// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: pushes the new line and then the name, with a test that compares addresses
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

#[cfg(test)]
mod tests {
    use super::sign;

    #[test]
    fn looks_right() {
        let signed = sign("See you soon.".to_string(), "Ada".to_string());
        assert_eq!(signed, "See you soon.\nAda");
    }

    #[test]
    fn is_still_the_same_letter() {
        let mut letter = String::with_capacity(200);
        letter.push_str("Hi");
        let before = letter.as_ptr();
        let after = sign(letter, String::from("Bo"));
        assert_eq!(before, after.as_ptr());
    }
}

// === accept: moves the letter to a new variable and pushes the name letter by letter
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push('\n');
    for c in name.chars() {
        signed.push(c);
    }
    return signed;
}

// === accept: adds with the plus sign, which keeps using the left text
pub fn sign(letter: String, name: String) -> String {
    letter + "\n" + &name
}

// === accept: prepares the ending as its own text and adds it with plus equals
pub fn sign(letter: String, name: String) -> String {
    // only the ending is new, the letter is not touched here
    let ending = format!("\n{name}");

    let mut letter = letter;
    letter += &ending;
    letter
}

// === accept: writes to the end of the letter with the write macro
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    match write!(letter, "\n{}", name) {
        Ok(_) => letter,
        Err(e) => panic!("could not write: {e}"),
    }
}

// === accept: lends the letter to a helper that adds one line, with debug printing
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    println!("before: {:?}", signed);
    add_line(&mut signed, &name);
    println!("after: {:?}", signed);
    signed
}

fn add_line(text: &mut String, line: &str) {
    text.push_str("\n");
    text.push_str(line);
}

// === accept: folds the pieces onto the letter
pub fn sign(letter: String, name: String) -> String {
    let pieces = ["\n", name.as_str()];
    pieces.iter().fold(letter, |text, piece| text + piece)
}

// === accept: extends the letter with a list of texts
pub fn sign(mut letter: String, name: String) -> String {
    let to_add: Vec<String> = vec![String::from("\n"), name];
    letter.extend(to_add);
    letter
}

// === accept: keeps the letter in a list, changes it there and takes it out again
pub fn sign(letter: String, name: String) -> String {
    let mut desk = vec![letter];
    desk[0].push_str("\n");
    desk[0].push_str(&name);
    // the only thing on the desk is our letter
    desk.remove(0)
}

// === accept: inserts at the position after the last character
pub fn sign(letter: String, name: String) -> String {
    let mut letter = letter;

    let end = letter.len();
    letter.insert(end, '\n');

    let end = letter.len();
    letter.insert_str(end, &name);

    letter
}

// === accept: turns the letter into its bytes, adds bytes and turns it back
pub fn sign(letter: String, name: String) -> String {
    // into_bytes gives me the same memory as a list, no copying
    let mut bytes = letter.into_bytes();
    bytes.push(b'\n');
    for b in name.as_bytes() {
        bytes.push(*b);
    }
    String::from_utf8(bytes).unwrap()
}

// === accept: wraps the letter in a struct with a method that signs it
struct Letter {
    text: String,
}

impl Letter {
    fn signed_by(mut self, name: &str) -> Letter {
        self.text.push('\n');
        self.text.push_str(name);
        self
    }
}

pub fn sign(letter: String, name: String) -> String {
    let letter = Letter { text: letter };
    letter.signed_by(&name).text
}

// === accept: reduces the list of letter and name, where the letter is the running value
pub fn sign(letter: String, name: String) -> String {
    vec![letter, name]
        .into_iter()
        .reduce(|mut so_far, next| {
            so_far.push('\n');
            so_far.push_str(&next);
            so_far
        })
        .unwrap()
}

// === accept: puts the new line in front of the name and then adds the name
pub fn sign(mut letter: String, mut name: String) -> String {
    name.insert(0, '\n');   // "Ada" -> "\nAda"
    letter.push_str(&name);
    letter
}

// === accept: starts with an empty text and swaps the letter into it
pub fn sign(letter: String, name: String) -> String {
    let mut letter = letter;
    let mut result = String::new();

    // after this result is the letter, and letter is the empty text
    std::mem::swap(&mut result, &mut letter);

    result.push_str("\n");
    result.push_str(&name);
    result
}

// === accept: two push_str calls on a mutable parameter
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === accept: rebind as mutable and push a character
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push('\n');
    signed.push_str(name.as_str());
    signed
}

// === accept: add-assign operator
pub fn sign(mut letter: String, name: String) -> String {
    letter += "\n";
    letter += &name;
    letter
}

// === accept: extend with an array of slices
pub fn sign(mut letter: String, name: String) -> String {
    letter.extend(["\n", &name]);
    letter
}

// === accept: extend with chained characters
pub fn sign(mut letter: String, name: String) -> String {
    letter.extend(std::iter::once('\n').chain(name.chars()));
    letter
}

// === accept: write macro appends to the letter
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    write!(letter, "\n{name}").expect("writing to a String");
    letter
}

// === accept: append formatted signature with push_str
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str(&format!("\n{name}"));
    letter
}

// === accept: insert at the end of the letter
pub fn sign(mut letter: String, name: String) -> String {
    let end = letter.len();
    letter.insert_str(end, &name);
    letter.insert(end, '\n');
    letter
}

// === accept: fold the pieces onto the letter
pub fn sign(letter: String, name: String) -> String {
    ["\n", name.as_str()].iter().fold(letter, |mut text, piece| {
        text.push_str(piece);
        text
    })
}

// === accept: trait method that signs in place
trait Sign {
    fn signed_by(self, name: &str) -> Self;
}

impl Sign for String {
    fn signed_by(mut self, name: &str) -> Self {
        self.reserve(name.len() + 1);
        self.push('\n');
        self.push_str(name);
        self
    }
}

pub fn sign(letter: String, name: String) -> String {
    letter.signed_by(&name)
}

// === accept: work on the bytes and turn them back into the same text
pub fn sign(letter: String, name: String) -> String {
    let mut bytes = letter.into_bytes();
    bytes.push(b'\n');
    bytes.extend_from_slice(name.as_bytes());
    String::from_utf8(bytes).expect("both parts are UTF-8")
}

// === accept: mem take moves the letter out before appending
pub fn sign(mut letter: String, name: String) -> String {
    let mut signed = std::mem::take(&mut letter);
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === accept: helper that appends through a mutable reference
fn add_line(text: &mut String, line: &str) {
    text.push('\n');
    text.push_str(line);
}

pub fn sign(mut letter: String, name: String) -> String {
    add_line(&mut letter, &name);
    letter
}

// === accept: builder wrapper around the given letter
struct Letter(String);

impl Letter {
    fn line(mut self, parts: impl IntoIterator<Item = char>) -> Self {
        self.0.push('\n');
        self.0.extend(parts);
        self
    }
}

pub fn sign(letter: String, name: String) -> String {
    let Letter(done) = Letter(letter).line(name.chars());
    done
}

// === accept: push a new line and the name onto a mut parameter
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === accept: rebind the letter as mut
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}

// === accept: one push of a formatted line
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str(&format!("\n{}", name));
    letter
}

// === accept: plus-equals on the letter
pub fn sign(letter: String, name: String) -> String {
    let mut letter = letter;
    letter += "\n";
    letter += &name;
    letter
}

// === accept: push_str with as_str and explicit return
pub fn sign(mut letter: String, name: String) -> String {
    // new line first
    letter.push_str("\n");
    // then the name
    letter.push_str(name.as_str());
    return letter;
}

// === accept: write! macro into the letter
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    write!(letter, "\n{name}").unwrap();
    letter
}

// === accept: plus operator on the letter
pub fn sign(letter: String, name: String) -> String {
    let signed = letter + "\n" + &name;
    signed
}

// === accept: insert_str at the end
pub fn sign(mut letter: String, name: String) -> String {
    let end = letter.len();
    letter.insert_str(end, "\n");
    letter.insert_str(end + 1, &name);
    letter
}

// === accept: extend with an array of text slices
pub fn sign(mut letter: String, name: String) -> String {
    letter.extend(["\n", name.as_str()]);
    letter
}

// === accept: push with an unused variable
pub fn sign(mut letter: String, name: String) -> String {
    let _unused = 0;
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === accept: to_owned newline pushed first
pub fn sign(mut letter: String, name: String) -> String {
    let newline = "\n".to_owned();
    letter.push_str(&newline);
    letter.push_str(&name);
    letter
}

// === accept: reserve room then push
pub fn sign(mut letter: String, name: String) -> String {
    letter.reserve(name.len() + 1);
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === accept: fmt::Write formats straight onto the end of the letter
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    write!(letter, "\n{name}").expect("a String never refuses text");
    letter
}

// === accept: a cursor over the letter's bytes writes at the end
use std::io::{Cursor, Seek, SeekFrom, Write};

pub fn sign(letter: String, name: String) -> String {
    let mut paper = Cursor::new(letter.into_bytes());
    paper.seek(SeekFrom::End(0)).unwrap();
    paper.write_all(b"\n").unwrap();
    paper.write_all(name.as_bytes()).unwrap();
    String::from_utf8(paper.into_inner()).unwrap()
}

// === accept: the letter becomes an OsString and comes back
use std::ffi::OsString;

pub fn sign(letter: String, name: String) -> String {
    let mut paper = OsString::from(letter);
    paper.push("\n");
    paper.push(name);
    paper.into_string().expect("two texts make a text")
}

// === accept: collecting owned strings reuses the first one, which is the letter
pub fn sign(letter: String, name: String) -> String {
    [letter, String::from("\n"), name].into_iter().collect()
}

// === accept: the letter is taken apart into pointer, length and capacity and rebuilt
pub fn sign(letter: String, name: String) -> String {
    let (start, len, room) = letter.into_raw_parts();
    // SAFETY: the three parts come from the letter, which has been given up.
    let mut signed = unsafe { String::from_raw_parts(start, len, room) };
    signed.reserve(name.len() + 1);
    signed.extend(std::iter::once('\n').chain(name.chars()));
    signed
}

// === accept: another thread signs the letter that is sent to it
use std::sync::mpsc;
use std::thread;

pub fn sign(letter: String, name: String) -> String {
    let (post, inbox) = mpsc::channel::<String>();
    let writer = thread::spawn(move || {
        let mut letter = inbox.recv().unwrap();
        letter.extend(["\n", &name]);
        letter
    });
    post.send(letter).unwrap();
    writer.join().unwrap()
}

// === accept: a round trip through a C string, also when there is a zero byte
use std::ffi::CString;

pub fn sign(letter: String, name: String) -> String {
    let mut bytes = match CString::new(letter) {
        Ok(text) => text.into_bytes(),
        Err(refused) => refused.into_vec(),
    };
    bytes.push(b'\n');
    bytes.append(&mut name.into_bytes());
    String::from_utf8(bytes).unwrap()
}

// === accept: the letter is shrunk to a boxed str and grown again
pub fn sign(letter: String, name: String) -> String {
    let tight: Box<str> = letter.into_boxed_str();
    let mut signed = tight.into_string();
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === accept: the signature goes in at the front and is rotated to the end
pub fn sign(letter: String, name: String) -> String {
    let mut bytes = letter.into_bytes();
    let signature = name.len() + 1;
    bytes.splice(..0, name.into_bytes());
    bytes.insert(0, b'\n');
    bytes.rotate_left(signature);
    String::from_utf8(bytes).unwrap()
}

// === accept: the letter lies on a shared desk behind a mutex
use std::sync::{Arc, Mutex};
use std::thread;

pub fn sign(letter: String, name: String) -> String {
    let desk = Arc::new(Mutex::new(letter));
    let same_desk = Arc::clone(&desk);
    thread::spawn(move || {
        let mut letter = same_desk.lock().unwrap();
        let end = letter.len();
        letter.insert(end, '\n');
        letter.insert_str(end + 1, &name);
    })
    .join()
    .unwrap();
    Arc::into_inner(desk).unwrap().into_inner().unwrap()
}

// === accept: the letter is boxed as Any and downcast back to a String
use std::any::Any;

pub fn sign(letter: String, name: String) -> String {
    let mut parcel: Box<dyn Any> = Box::new(letter);
    if let Some(letter) = parcel.downcast_mut::<String>() {
        letter.replace_range(letter.len().., &format!("\n{name}"));
    }
    *parcel.downcast::<String>().unwrap()
}

// === accept: a path lends out the text inside it for writing
use std::path::PathBuf;

pub fn sign(letter: String, name: String) -> String {
    let mut path = PathBuf::from(letter);
    let text = path.as_mut_os_string();
    text.push("\n");
    text.push(&name);
    path.into_os_string().into_string().unwrap()
}

// === accept: the letter is leaked as a boxed str, caught again and then signed
pub fn sign(letter: String, name: String) -> String {
    let loose: &'static mut str = Box::leak(letter.into_boxed_str());
    // SAFETY: the reference comes straight from Box::leak and is not used again.
    let caught: Box<str> = unsafe { Box::from_raw(loose) };
    String::from(caught) + &format!("\n{name}")
}

// === accept: spare room behind the letter is filled byte by byte
pub fn sign(letter: String, name: String) -> String {
    let mut bytes = letter.into_bytes();
    let extra = name.len() + 1;
    bytes.reserve_exact(extra);
    let old = bytes.len();
    for (slot, byte) in bytes.spare_capacity_mut().iter_mut().zip([b'\n'].into_iter().chain(name.into_bytes())) {
        slot.write(byte);
    }
    // SAFETY: exactly `extra` bytes behind the old end were written just now.
    unsafe { bytes.set_len(old + extra) };
    String::from_utf8(bytes).unwrap()
}

// === accept: a byte deque takes over the letter's memory and gives it back
use std::collections::VecDeque;

pub fn sign(letter: String, name: String) -> String {
    let mut bytes = VecDeque::from(letter.into_bytes());
    bytes.push_back(b'\n');
    bytes.extend(name.bytes());
    String::from_utf8(bytes.into()).unwrap()
}

// === accept: an owned Cow is edited through to_mut
use std::borrow::Cow;

pub fn sign(letter: String, name: String) -> String {
    let mut text: Cow<'static, str> = Cow::Owned(letter);
    let inside = text.to_mut();
    inside.push('\n');
    inside.push_str(&name);
    text.into_owned()
}

// === accept: a closure holds a second handle to the letter and writes each character
use std::cell::RefCell;
use std::rc::Rc;

pub fn sign(letter: String, name: String) -> String {
    let shared = Rc::new(RefCell::new(letter));
    let pen = Rc::clone(&shared);
    let write = move |c: char| pen.borrow_mut().push(c);
    write('\n');
    name.chars().for_each(&write);
    drop(write);
    Rc::try_unwrap(shared).unwrap().into_inner()
}

// === accept: mut parameters with push and add assign
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter += name.as_str();
    letter
}

// === accept: reserve once then extend with characters
pub fn sign(mut letter: String, name: String) -> String {
    letter.reserve(name.len() + 1);
    letter.extend(std::iter::once('\n').chain(name.chars()));
    letter
}

// === accept: write macro into the letter
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    write!(&mut letter, "\n{name}").expect("writing to a String");
    letter
}

// === accept: manual character loop
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    let mut rest = name.chars();
    while let Some(c) = rest.next() {
        letter.push(c);
    }
    letter
}

// === accept: recursion appending one character at a time
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    append(&mut letter, name.chars());
    letter
}

fn append(out: &mut String, mut rest: std::str::Chars<'_>) {
    if let Some(c) = rest.next() {
        out.push(c);
        append(out, rest);
    }
}

// === accept: unsafe copy into spare capacity
pub fn sign(mut letter: String, name: String) -> String {
    let extra = name.len() + 1;
    letter.reserve(extra);
    // SAFETY: extra bytes are reserved; a newline and a whole UTF-8 string are written.
    unsafe {
        let v = letter.as_mut_vec();
        let old = v.len();
        let end = v.as_mut_ptr().add(old);
        end.write(b'\n');
        std::ptr::copy_nonoverlapping(name.as_ptr(), end.add(1), name.len());
        v.set_len(old + extra);
    }
    letter
}

// === accept: go through the byte vector and back without copying
pub fn sign(letter: String, name: String) -> String {
    let mut bytes = letter.into_bytes();
    bytes.push(b'\n');
    bytes.extend_from_slice(name.as_bytes());
    String::from_utf8(bytes).expect("two UTF-8 strings and a newline")
}

// === accept: scoped thread does the appending
pub fn sign(mut letter: String, name: String) -> String {
    std::thread::scope(|s| {
        s.spawn(|| {
            letter.push('\n');
            letter.push_str(&name);
        });
    });
    letter
}

// === accept: helper guard with Drop that signs on scope exit
struct Signature<'a> {
    page: &'a mut String,
    name: String,
}

impl Drop for Signature<'_> {
    fn drop(&mut self) {
        self.page.push('\n');
        self.page.push_str(&self.name);
    }
}

pub fn sign(mut letter: String, name: String) -> String {
    drop(Signature { page: &mut letter, name });
    letter
}

// === accept: insert at the end position
pub fn sign(mut letter: String, name: String) -> String {
    letter.insert(letter.len(), '\n');
    letter.insert_str(letter.len(), &name);
    letter
}

// === accept: take the text out of a mutable reference helper
pub fn sign(mut letter: String, name: String) -> String {
    add_line(&mut letter, &name);
    std::mem::take(&mut letter)
}

fn add_line(page: &mut String, line: &str) {
    let before = page.len();
    page.push('\n');
    page.push_str(line);
    assert_eq!(page.len(), before + line.len() + 1);
}

// === accept: reuse the name buffer for the newline then append it
pub fn sign(letter: String, mut name: String) -> String {
    let mut signed = letter;
    name.insert(0, '\n');
    signed.extend([name]);
    signed
}

// === accept: rebuild the String from its own raw parts
use std::mem::ManuallyDrop;

pub fn sign(letter: String, name: String) -> String {
    let mut old = ManuallyDrop::new(letter);
    // SAFETY: the parts come from a String that will not be dropped or used again.
    let mut signed = unsafe { String::from_raw_parts(old.as_mut_ptr(), old.len(), old.capacity()) };
    for piece in ["\n", name.as_str()] {
        signed.push_str(piece);
    }
    signed
}

// === accept: the bytes of the letter are made longer and become a text again
pub fn sign(letter: String, name: String) -> String {
    let mut bytes = letter.into_bytes();
    bytes.push(b'\n');
    bytes.append(&mut name.into_bytes());
    match String::from_utf8(bytes) {
        Ok(letter) => letter,
        Err(problem) => panic!("two good texts cannot make a bad one: {problem}"),
    }
}

// === accept: write macro with the letter as paper, and it prints what it does
use std::fmt::Write as _;

pub fn sign(mut letter: String, name: String) -> String {
    println!("before: {letter:?}");
    write!(letter, "\n{name}").expect("writing to a String cannot fail");
    println!("after: {letter:?}");
    letter
}

// === accept: asks for far more memory than needed, so the letter moves to another place
pub fn sign(letter: String, name: String) -> String {
    let mut envelope = String::with_capacity(4096);
    envelope.push_str("Signed by ");
    envelope.push_str(&name);
    let mut signed = letter;
    signed.reserve(1024 * 1024);
    signed.push('\n');
    signed.push_str(&name);
    println!("{envelope}");
    signed
}

// === accept: gives spare memory back before and after signing
pub fn sign(mut letter: String, name: String) -> String {
    letter.shrink_to_fit();
    letter.push('\n');
    letter.push_str(name.as_str());
    letter.shrink_to_fit();
    letter
}

// === accept: another thread signs and sends the letter back through a channel
use std::sync::mpsc::sync_channel;
use std::thread;

pub fn sign(letter: String, name: String) -> String {
    let (to_boss, on_desk) = sync_channel::<(String, String)>(0);
    let (to_me, back) = sync_channel::<String>(0);
    let boss = thread::spawn(move || {
        for (mut letter, name) in on_desk {
            letter.extend(["\n", &name]);
            to_me.send(letter).unwrap();
        }
    });
    to_boss.send((letter, name)).unwrap();
    drop(to_boss);
    let letter = back.recv().unwrap();
    boss.join().unwrap();
    letter
}

// === accept: the letter lies in a static drawer while it is being signed
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

static DRAWER: Mutex<BTreeMap<u64, String>> = Mutex::new(BTreeMap::new());
static NEXT: AtomicU64 = AtomicU64::new(1);

fn drawer() -> MutexGuard<'static, BTreeMap<u64, String>> {
    DRAWER.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn sign(letter: String, name: String) -> String {
    let ticket = NEXT.fetch_add(1, Ordering::Relaxed);
    drawer().insert(ticket, letter);
    if let Some(letter) = drawer().get_mut(&ticket) {
        letter.push('\n');
        letter.push_str(&name);
    }
    drawer().remove(&ticket).expect("nobody else has this ticket")
}

// === accept: the pen breaks with a panic, and the letter is saved from it
use std::panic::{AssertUnwindSafe, catch_unwind};

pub fn sign(letter: String, name: String) -> String {
    let mut desk = Some(letter);
    let accident = catch_unwind(AssertUnwindSafe(|| {
        let paper = desk.as_mut().unwrap();
        paper.push('\n');
        for (i, c) in name.chars().enumerate() {
            assert!(i < 2, "the pen broke");
            paper.push(c);
        }
    }));
    let mut letter = desk.take().unwrap();
    if accident.is_err() {
        letter.extend(name.chars().skip(2));
    }
    letter
}

// === accept: one character at a time, with a pause
use std::{thread::sleep, time::Duration};

pub fn sign(letter: String, name: String) -> String {
    let pause = Duration::from_millis(15);
    let mut signed = letter;
    signed.push('\u{000A}');
    sleep(pause);
    let mut rest = name.as_str();
    while let Some(c) = rest.chars().next() {
        signed.insert(signed.len(), c);
        rest = &rest[c.len_utf8()..];
    }
    sleep(pause);
    signed
}

// === accept: other names for the types, for the parameters and for the function, made by a macro
mod büro {
    pub type Brief = std::string::String;
    pub type Text = Brief;

    macro_rules! unterschreiben {
        ($(#[$meta:meta])* $fn_name:ident, $($umbruch:literal)+) => {
            $(#[$meta])*
            pub fn $fn_name(mut schöner_brief: Brief, ñame: Text) -> self::Text {
                $( schöner_brief += $umbruch; )+
                schöner_brief += &ñame;
                schöner_brief
            }
        };
    }

    unterschreiben! {
        /// Signs.
        #[inline]
        hidden, "
"
    }
}

pub use büro::hidden as sign;

// === accept: no_std crate that replaces the empty range at the end
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
use alloc::string::String;

pub fn sign(mut letter: String, name: String) -> String {
    let end = letter.len();
    letter.replace_range(end.., &name);
    letter.insert(end, '\n');
    letter
}

// === accept: a type that holds the letter and gives it back when it is dropped
use std::cell::RefCell;
use std::rc::Rc;

struct Desk {
    paper: String,
    tray: Rc<RefCell<Vec<String>>>,
}

impl Drop for Desk {
    fn drop(&mut self) {
        let finished = std::mem::take(&mut self.paper);
        self.tray.borrow_mut().push(finished);
    }
}

pub fn sign(letter: String, name: String) -> String {
    let tray = Rc::new(RefCell::new(Vec::new()));
    {
        let mut desk = Desk { paper: letter, tray: Rc::clone(&tray) };
        desk.paper.push('\n');
        desk.paper.push_str(&name);
    }
    tray.borrow_mut().pop().unwrap()
}

// === accept: takes the letter apart into pointer, length and capacity and writes into its memory
use std::mem::ManuallyDrop;
use std::ptr;

pub fn sign(mut letter: String, name: String) -> String {
    letter.reserve(name.len() + 1);
    let mut letter = ManuallyDrop::new(letter.into_bytes());
    let (start, len, capacity) = (letter.as_mut_ptr(), letter.len(), letter.capacity());
    // SAFETY: there is room for one more byte and the name, `name` lives somewhere else,
    // and the old owner is never dropped.
    unsafe {
        start.add(len).write(b'\n');
        ptr::copy_nonoverlapping(name.as_ptr(), start.add(len + 1), name.len());
        String::from_raw_parts(start, len + 1 + name.len(), capacity)
    }
}

// === accept: the new line goes in front of the name first, then a boxed letter is made longer
pub fn sign(letter: String, mut name: String) -> String {
    name.insert(0, '\n');
    let boxed: Box<str> = letter.into_boxed_str();
    let mut letter: String = boxed.into_string();
    letter.push_str(&name);
    letter
}

// === accept: doc test, own tests, a main function and a hidden String type
//! ```
//! let letter = "Hi".to_string();
//! assert_eq!(exercise::sign(letter, "Bo".to_string()), "Hi\nBo");
//! ```
#![allow(dead_code)]

type S = std::string::String;

mod paper {
    /// This is not the standard String.
    pub struct String {
        pub inner: super::S,
    }

    impl String {
        pub fn push_str(self, more: &str) -> Self {
            let Self { mut inner } = self;
            inner.push_str(more);
            Self { inner }
        }
    }
}
use paper::String;

/// `sign(letter, name)` puts the name under the letter.
#[must_use]
pub fn sign(letter: S, name: S) -> S {
    String { inner: letter }.push_str("\n").push_str(&name).inner
}

fn main() {
    println!("{}", sign("See you soon.".into(), "Ada".into()));
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(super::sign("a".into(), "b".into()), "a\nb");
    }

    #[test]
    #[should_panic]
    fn it_fails() {
        assert_eq!(super::sign("a".into(), "b".into()), "ab");
    }
}

// === accept: shadowed
pub fn sign(letter: String, name: String) -> String { let mut letter = letter; letter.push_str("\n"); letter.push_str(&name); letter }

// === accept: push_str(&format!)
pub fn sign(letter: String, name: String) -> String { let mut signed = letter; signed.push_str(&format!("\n{name}")); return signed; }

// === accept: insert at end
pub fn sign(mut letter: String, name: String) -> String { letter.insert_str(letter.len(), "\n"); let n = letter.len(); letter.insert_str(n, &name); letter }

// === accept: &mut helper
pub fn sign(mut letter: String, name: String) -> String { add(&mut letter, &name); letter }
fn add(l: &mut String, n: &str) { l.push('\n'); l.push_str(n); }

// === accept: through bytes
pub fn sign(letter: String, name: String) -> String { let mut b = letter.into_bytes(); b.push(10); b.extend(name.bytes()); String::from_utf8(b).unwrap() }

// === accept: reserve_exact
pub fn sign(mut letter: String, name: String) -> String { letter.reserve_exact(name.len() + 1); letter.push('\n'); letter.push_str(&name); letter }

// === accept: shrinks first
pub fn sign(mut letter: String, name: String) -> String { letter.shrink_to_fit(); letter.push('\n'); letter.push_str(&name); letter }

// === accept: through a box
pub fn sign(letter: String, name: String) -> String { let mut s = letter.into_boxed_str().into_string(); s.push('\n'); s.push_str(&name); s }

// === accept: collect strings
pub fn sign(letter: String, name: String) -> String { [letter, "\n".to_string(), name].into_iter().collect() }

// === accept: deque of bytes
pub fn sign(letter: String, name: String) -> String { let mut d = std::collections::VecDeque::from(letter.into_bytes()); d.push_back(10); d.extend(name.bytes()); String::from_utf8(d.into()).unwrap() }

// === accept: in a thread
pub fn sign(mut letter: String, name: String) -> String { std::thread::spawn(move || { letter.push('\n'); letter.push_str(&name); letter }).join().unwrap() }

// === accept: Shrinks the letter before adding the name
pub fn sign(mut letter: String, name: String) -> String {
    letter.shrink_to_fit();
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === accept: Goes through a boxed text and back
pub fn sign(letter: String, name: String) -> String {
    let page: Box<str> = letter.into_boxed_str();
    let mut signed = page.into_string();
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === accept: Asks for a lot of extra room first
pub fn sign(mut letter: String, name: String) -> String {
    letter.reserve(100_000);
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === accept: Gives the types other names
type Letter = String;
type Name = String;

pub fn sign(mut letter: Letter, name: Name) -> Letter {
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: makes a new text with format
pub fn sign(letter: String, name: String) -> String {
    format!("{letter}\n{name}")
}

// === reject: joins letter and name into a new text
pub fn sign(letter: String, name: String) -> String {
    let lines = vec![letter, name];
    lines.join("\n")
}

// === reject: signs a clone and returns the clone
pub fn sign(letter: String, name: String) -> String {
    // letter is not mut, so take a version that I can change
    let mut signed = letter.clone();
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}

// === reject: copies the letter character by character into a new text
pub fn sign(letter: String, name: String) -> String {
    let mut result = String::with_capacity(letter.len() + name.len() + 1);
    for c in letter.chars() {
        result.push(c);
    }
    result.push('\n');
    for c in name.chars() {
        result.push(c);
    }
    result
}

// === reject: forgets the new line before the name
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    // push_str puts the name below the letter
    signed.push_str(&name);
    signed
}

// === reject: writes whole lines, so there is a new line after the name as well
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    writeln!(letter).unwrap();
    writeln!(letter, "{name}").unwrap();
    letter
}

// === reject: signs a clone but returns the letter without a signature
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter.clone();
    signed.push_str("\n");
    signed.push_str(&name);
    println!("signed: {signed}");
    // the rule says: return the letter that was given
    letter
}

// === reject: assigns a new text to the same variable and takes that for changing the letter
pub fn sign(mut letter: String, name: String) -> String {
    // still the same variable, so still the same letter
    letter = format!("{}\n{}", letter, name);
    letter
}

// === reject: puts the letter in front of the name and returns the name text
pub fn sign(letter: String, name: String) -> String {
    let mut name = name;
    name.insert(0, '\n');
    name.insert_str(0, &letter);
    name
}

// === reject: leaves out the new line when the letter already ends with one
pub fn sign(mut letter: String, name: String) -> String {
    if !letter.ends_with('\n') {
        letter.push('\n');
    }
    letter.push_str(&name);
    letter
}

// === reject: splits the letter into lines and glues a new text together, which also loses a last new line
pub fn sign(letter: String, name: String) -> String {
    let mut lines: Vec<&str> = letter.lines().collect();
    lines.push(&name);
    let mut text = String::new();
    for (i, line) in lines.iter().enumerate() {
        if i != 0 {
            text += "\n";
        }
        text += line;
    }
    text
}

// === reject: changes the first line so that the letter is only borrowed and nothing is returned
pub fn sign(letter: &mut String, name: String) {
    letter.push_str("\n");
    letter.push_str(&name);
}

// === reject: pushes the name without the ampersand, so it does not compile
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(name);
    signed
}

// === reject: thinks push_str returns the longer text, so it does not compile
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str("\n");
    return letter.push_str(&name);
}

// === reject: forgets mut, so it does not compile
pub fn sign(letter: String, name: String) -> String {
    let signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}

// === reject: clone of the letter is signed and returned
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter.clone();
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: concat of slices builds a new text
pub fn sign(letter: String, name: String) -> String {
    [letter.as_str(), name.as_str()].join("\n")
}

// === reject: collected characters form a new text
pub fn sign(letter: String, name: String) -> String {
    letter
        .chars()
        .chain(['\n'])
        .chain(name.chars())
        .collect()
}

// === reject: copy of a borrowed letter gets the plus operator
pub fn sign(letter: String, name: String) -> String {
    letter.to_owned() + "\n" + &name
}

// === reject: new buffer with capacity filled from the letter
pub fn sign(letter: String, name: String) -> String {
    let mut signed = String::with_capacity(letter.len() + name.len() + 1);
    signed += &letter;
    signed += "\n";
    signed += &name;
    signed
}

// === reject: new line left out
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str(&name);
    letter
}

// === reject: extra new line after the name
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    write!(letter, "\n{name}\n").unwrap();
    letter
}

// === reject: writeln puts the new line after the name
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    writeln!(letter, "{name}").unwrap();
    letter
}

// === reject: name put in front of the letter
pub fn sign(mut letter: String, name: String) -> String {
    letter.insert_str(0, &name);
    letter.insert(name.len(), '\n');
    letter
}

// === reject: returns the letter from before the change
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter.clone();
    signed.push('\n');
    signed.push_str(&name);
    letter
}

// === reject: trailing white space of the letter is cut off first
pub fn sign(mut letter: String, name: String) -> String {
    letter.truncate(letter.trim_end().len());
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: pushes onto the parameter without marking it mutable
pub fn sign(letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: push_str given the name without a reference
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(name);
    letter
}

// === reject: a space instead of a new line
pub fn sign(mut letter: String, name: String) -> String {
    letter.push(' ');
    letter.push_str(&name);
    letter
}

// === reject: adds a new line after the name as well
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(&name);
    letter.push('\n');
    letter
}

// === reject: name written before the new line
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str(&name);
    letter.push('\n');
    letter
}

// === reject: letter not marked mut (does not compile)
pub fn sign(letter: String, name: String) -> String {
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === reject: returns only the name
pub fn sign(letter: String, name: String) -> String {
    let _ = letter;
    name
}

// === reject: pushes a backslash and n as two characters
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str("\\n");
    letter.push_str(&name);
    letter
}

// === reject: changes the signature to a mutable borrow with no return
pub fn sign(letter: &mut String, name: String) {
    letter.push('\n');
    letter.push_str(&name);
}

// === reject: two new lines before the name
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str("\n\n");
    letter.push_str(&name);
    letter
}

// === reject: name put in brackets after the new line
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push('[');
    letter.push_str(&name);
    letter.push(']');
    letter
}

// === reject: join copies the letter and the name into a new text
pub fn sign(letter: String, name: String) -> String {
    [letter, name].join("\n")
}

// === reject: a roomier string is made first and the letter is copied into it
pub fn sign(letter: String, name: String) -> String {
    let mut signed = String::with_capacity(letter.len() + 1 + name.len());
    signed.push_str(&letter);
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: the borrowed Cow copies the letter as soon as something is added
use std::borrow::Cow;

pub fn sign(letter: String, name: String) -> String {
    let mut text = Cow::Borrowed(letter.as_str());
    text += "\n";
    text += name.as_str();
    text.into_owned()
}

// === reject: the letter is put in front of the name, so the name's text is returned
pub fn sign(letter: String, mut name: String) -> String {
    name.insert(0, '\n');
    name.insert_str(0, &letter);
    name
}

// === reject: characters are counted instead of bytes, so the signature lands inside an accented letter
pub fn sign(mut letter: String, name: String) -> String {
    let end = letter.chars().count();
    letter.insert_str(end, "\n");
    letter.insert_str(end + 1, &name);
    letter
}

// === reject: a path push puts a slash between letter and name
use std::path::PathBuf;

pub fn sign(letter: String, name: String) -> String {
    let mut page = PathBuf::from(letter);
    page.push(name);
    page.into_os_string().into_string().unwrap()
}

// === reject: a new cursor starts at the front, so the signature overwrites the letter
use std::io::{Cursor, Write};

pub fn sign(letter: String, name: String) -> String {
    let mut paper = Cursor::new(letter.into_bytes());
    write!(paper, "\n{name}").unwrap();
    String::from_utf8_lossy_owned(paper.into_inner())
}

// === reject: from_utf8_lossy borrows the bytes, so into_owned makes a copy
pub fn sign(letter: String, name: String) -> String {
    let mut bytes = letter.into_bytes();
    bytes.push(b'\n');
    bytes.extend_from_slice(name.as_bytes());
    String::from_utf8_lossy(&bytes).into_owned()
}

// === reject: bytes of the name become separate characters, so accented names are garbled
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.extend(name.bytes().map(char::from));
    letter
}

// === reject: empty space at the end of the letter is cut off before signing
pub fn sign(mut letter: String, name: String) -> String {
    letter.truncate(letter.trim_end().len());
    letter.extend(["\n", name.trim()]);
    letter
}

// === reject: a counted str is made from the letter, which copies the text twice
use std::sync::Arc;

pub fn sign(letter: String, name: String) -> String {
    let shared: Arc<str> = Arc::from(letter);
    let mut signed = String::from(&*shared);
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: the text is drained out of the letter into a new string
pub fn sign(mut letter: String, name: String) -> String {
    letter.drain(..).chain(['\n']).chain(name.chars()).collect()
}

// === reject: take on a mutable borrow of the letter that was never marked mut does not compile
pub fn sign(letter: String, name: String) -> String {
    let mut signed = std::mem::take(&mut letter);
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: name put at the front of the letter
pub fn sign(mut letter: String, name: String) -> String {
    letter.insert(0, '\n');
    letter.insert_str(0, &name);
    letter
}

// === reject: no new line when the letter is empty
pub fn sign(mut letter: String, name: String) -> String {
    if !letter.is_empty() {
        letter.push('\n');
    }
    letter.push_str(&name);
    letter
}

// === reject: name bytes pushed as characters
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    for &b in name.as_bytes() {
        letter.push(b as char);
    }
    letter
}

// === reject: only the first 32 characters of the name are added
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.extend(name.chars().take(32));
    letter
}

// === reject: C style terminator pushed after the name
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(&name);
    letter.push('\0');
    letter
}

// === reject: first line changed to borrow the name
pub fn sign(mut letter: String, name: &str) -> String {
    letter.push('\n');
    letter.push_str(name);
    letter
}

// === reject: a copy that is hidden in a Cow
use std::borrow::Cow;

pub fn sign(letter: String, name: String) -> String {
    let mut paper = Cow::from(&letter);
    paper.to_mut().push('\n');
    paper.to_mut().push_str(&name);
    paper.into_owned()
}

// === reject: collects the lines in a list and joins them into a new text
pub fn sign(letter: String, name: String) -> String {
    let mut lines: Vec<&str> = letter.split('\n').collect();
    lines.push(&name);
    lines.join("\n")
}

// === reject: a letter with spare memory is replaced by a tight copy
pub fn sign(letter: String, name: String) -> String {
    let mut signed = if letter.capacity() > letter.len() {
        // do not keep memory that is not needed
        String::from(letter.as_str())
    } else {
        letter
    };
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: there is another new line after the name
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    writeln!(letter, "{name}").unwrap();
    letter
}

// === reject: spaces and new lines at the end of the letter are taken away first
pub fn sign(mut letter: String, name: String) -> String {
    let length = letter.trim_end().len();
    letter.truncate(length);
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: the name goes under the first sentence instead of at the end
pub fn sign(mut letter: String, name: String) -> String {
    let end = letter.find('.').map_or(letter.len(), |dot| dot + 1);
    letter.insert_str(end, &name);
    letter.insert(end, '\n');
    letter
}

// === reject: counts characters and not bytes, so the name lands inside a letter with accents
pub fn sign(mut letter: String, name: String) -> String {
    let end = letter.chars().count();
    letter.insert(end, '\n');
    letter.insert_str(end + 1, &name);
    letter
}

// === reject: the two parameters have changed places
pub fn sign(name: String, letter: String) -> String {
    let mut signed = letter;
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: Windows line endings in the letter are replaced, which makes a new text
pub fn sign(mut letter: String, name: String) -> String {
    if letter.contains('\r') {
        letter = letter.replace("\r\n", "\n");
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: later letters still have the earlier ones above them
use std::sync::Mutex;

static DESK: Mutex<String> = Mutex::new(String::new());

pub fn sign(letter: String, name: String) -> String {
    let mut desk = DESK.lock().unwrap();
    if desk.is_empty() {
        *desk = letter;
    } else {
        desk.push_str(&letter);
    }
    desk.push('\n');
    desk.push_str(&name);
    let copy = desk.clone();
    std::mem::replace(&mut *desk, copy)
}

// === reject: does not sign a letter that already ends with the name
pub fn sign(mut letter: String, name: String) -> String {
    if letter.ends_with(&name) {
        return letter;
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: the name is only printed under the letter
pub fn sign(letter: String, name: String) -> String {
    println!("{letter}");
    println!("{name}");
    letter
}

// === reject: signs an empty text because the letter was taken out of its variable
pub fn sign(mut letter: String, name: String) -> String {
    let original = std::mem::take(&mut letter);
    letter.push('\n');
    letter.push_str(&name);
    println!("{original}{letter}");
    letter
}

// === reject: copy that lands on the old address
pub fn sign(letter: String, name: String) -> String { let c = letter.clone(); drop(letter); let mut d = c.clone(); d.push('\n'); d.push_str(&name); d }

// === reject: right by chance
pub fn sign(mut letter: String, name: String) -> String { let s: std::collections::HashSet<i32> = (0..8).collect(); if *s.iter().next().unwrap() != 3 { letter.push('\n'); } letter.push_str(&name); letter }

// === reject: concat
pub fn sign(letter: String, name: String) -> String { [letter, "\n".into(), name].concat() }

// === reject: name before letter
pub fn sign(letter: String, name: String) -> String { let mut s = name; s.push('\n'); s.push_str(&letter); s }

// === reject: returns the name
pub fn sign(_letter: String, name: String) -> String { name }

// === reject: \r\n
pub fn sign(mut letter: String, name: String) -> String { letter.push_str("\r\n"); letter.push_str(&name); letter }

// === reject: with_capacity copy
pub fn sign(letter: String, name: String) -> String { let mut s = String::with_capacity(2000); s.push_str(&letter); s.push('\n'); s.push_str(&name); s }

// === reject: trims the letter
pub fn sign(letter: String, name: String) -> String { let mut s = letter; let n = s.find("\n\n").unwrap_or(s.len()); s.truncate(n); s.push('\n'); s.push_str(&name); s }

// === reject: Trims the name
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(name.trim());
    letter
}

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

// === accept: moves the letter into a new variable first
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === accept: write! straight into the letter
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    // looks like format!, but it writes to the end of the letter itself
    write!(letter, "\n{name}").unwrap();
    letter
}

// === accept: format! makes only the part that is added
pub fn sign(mut letter: String, name: String) -> String {
    let ending = format!("\n{name}");
    letter.push_str(&ending);
    letter
}

// === accept: puts the new line in front of the name first
pub fn sign(mut letter: String, mut name: String) -> String {
    name.insert(0, '\n');
    letter += &name;
    letter
}

// === accept: extend with a list of pieces
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.extend(["\n", name.as_str()]);
    return signed;
}

// === accept: insert_str at the very end
pub fn sign(mut letter: String, name: String) -> String {
    let end = letter.len();
    letter.insert_str(end, &name);
    letter.insert_str(end, "\n");
    letter
}

// === accept: replaces the empty piece at the end
pub fn sign(mut letter: String, name: String) -> String {
    letter.replace_range(letter.len().., "\n");
    letter.replace_range(letter.len().., &name);
    letter
}

// === accept: takes the letter apart into its bytes and back, in the same block
pub fn sign(letter: String, name: String) -> String {
    let mut bytes: Vec<u8> = letter.into_bytes();
    bytes.push(10);
    bytes.extend_from_slice(name.as_bytes());
    String::from_utf8(bytes).expect("two good texts make a good text")
}

// === accept: every line of the name brings its own new line, also when the name is empty
pub fn sign(mut letter: String, name: String) -> String {
    for line in name.split('\n') {
        letter.push('\n');
        letter.push_str(line);
    }
    letter
}

// === accept: fold passes the letter on from char to char
pub fn sign(letter: String, name: String) -> String {
    std::iter::once('\n')
        .chain(name.chars())
        .fold(letter, |mut so_far, c| {
            so_far.push(c);
            so_far
        })
}

// === accept: a struct that owns the letter for a while
struct Letter {
    text: String,
}

impl Letter {
    fn line_break(mut self) -> Self {
        self.text.push('\n');
        self
    }

    fn add(mut self, more: &str) -> Self {
        self.text.push_str(more);
        self
    }

    fn finish(self) -> String {
        self.text
    }
}

pub fn sign(letter: String, name: String) -> String {
    Letter { text: letter }.line_break().add(&name).finish()
}

// === accept: mem::take and mem::swap, the letter changes its place but not its block
pub fn sign(mut letter: String, name: String) -> String {
    let mut desk = std::mem::take(&mut letter);
    desk.push('\n');
    desk.push_str(&name);
    std::mem::swap(&mut desk, &mut letter);
    letter
}

// === accept: another thread signs and sends the letter back
use std::sync::mpsc::channel;

pub fn sign(letter: String, name: String) -> String {
    let (post, letterbox) = channel::<String>();
    std::thread::spawn(move || {
        let mut letter = letter;
        letter.push('\n');
        letter.push_str(&name);
        post.send(letter).unwrap();
    });
    letterbox.recv().unwrap()
}

// === accept: helper that changes the letter through &mut, with an extra println!
fn add_line(text: &mut String, line: &str) {
    text.push('\n');
    text.push_str(line);
}

pub fn sign(letter: String, name: String) -> String {
    println!("signing a letter of {} bytes", letter.len());
    let mut letter = letter;
    add_line(&mut letter, &name);
    letter
}

// === accept: asks for enough room first and returns early for an empty name
pub fn sign(mut letter: String, name: String) -> String {
    letter.reserve(name.len() + 1);
    letter.push('\n');
    if name.is_empty() {
        return letter;
    }
    letter.push_str(&name);
    letter
}

// === accept: the letter lies in a list and is taken out again, only the name is cloned
pub fn sign(letter: String, name: String) -> String {
    let mut desk = vec![letter];
    desk[0].push_str("\n");
    desk[0].push_str(&name.clone());
    desk.pop().unwrap()
}

// === accept: recursion over the pieces that still have to be added
pub fn sign(letter: String, name: String) -> String {
    add_all(letter, &["\n", &name])
}

fn add_all(mut letter: String, pieces: &[&str]) -> String {
    match pieces {
        [] => letter,
        [first, rest @ ..] => {
            letter.push_str(first);
            add_all(letter, rest)
        }
    }
}

// === accept: empties the name letter by letter into the letter
pub fn sign(letter: String, mut name: String) -> String {
    let mut signed = letter;
    signed.push(char::from(10u8));
    for c in name.drain(..) {
        signed.push(c);
    }
    assert!(name.is_empty());
    signed
}

// === accept: a Cow that owns the letter, and gives it back
use std::borrow::Cow;

pub fn sign(letter: String, name: String) -> String {
    let mut paper: Cow<'static, str> = Cow::Owned(letter);
    paper.to_mut().push('\n');
    paper.to_mut().push_str(&name);
    paper.into_owned()
}

// === accept: other parameter names, a closure, odd formatting, and a test of its own
pub fn sign(l:String,n:String)->String{let mut l=l;let mut add=|s:&str|l.push_str(s)
    ;add("\n")
    ;add(&n)
    ;l}

#[cfg(test)]
mod tests {
    use super::sign;

    #[test]
    fn ada() {
        assert_eq!(sign("Hi".to_string(), "Ada".to_string()), "Hi\nAda");
    }
}

// === accept: the way of the hints, with return and a needless semicolon
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    return signed;
}

// === accept: += and a char that is turned into a text
pub fn sign(mut letter: String, name: String) -> String {
    letter += &'\n'.to_string();
    letter += name.as_str();
    letter
}

// === accept: format! makes only the ending, the letter stays the original
pub fn sign(letter: String, name: String) -> String {
    let mut letter = letter;
    let ending = format!("\n{}", name);
    letter.push_str(&ending);
    letter
}

// === accept: clones the name, not the letter
pub fn sign(letter: String, name: String) -> String {
    // I do not want letter.clone() here, only a second name.
    let signature = name.clone();
    let mut signed = letter;
    signed.push('\n');
    signed.push_str(&signature);
    drop(name);
    signed
}

// === accept: puts the new line at the front of the name first
pub fn sign(mut letter: String, mut name: String) -> String {
    name.insert(0, '\n');
    letter.push_str(&name);
    letter
}

// === accept: works on the bytes and turns them back into the same text
pub fn sign(letter: String, name: String) -> String {
    let mut bytes = letter.into_bytes();
    bytes.push(b'\n');
    bytes.append(&mut name.into_bytes());
    String::from_utf8(bytes).unwrap()
}

// === accept: letter by letter with a loop
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    for c in name.chars() {
        letter.push(c);
    }
    letter
}

// === accept: a new line in front of every piece of the name between new lines
pub fn sign(mut letter: String, name: String) -> String {
    // split always gives at least one piece, so there is always at least one new line
    for piece in name.split('\n') {
        letter.push('\n');
        letter.push_str(piece);
    }
    letter
}

// === accept: fold that hands the letter on from step to step
pub fn sign(letter: String, name: String) -> String {
    ["\n", &name]
        .into_iter()
        .fold(letter, |so_far, part| so_far + part)
}

// === accept: recursion over the parts to add
pub fn sign(letter: String, name: String) -> String {
    add_all(letter, &["\n", &name])
}

fn add_all(mut text: String, parts: &[&str]) -> String {
    match parts {
        [] => text,
        [first, rest @ ..] => {
            text.push_str(first);
            add_all(text, rest)
        }
    }
}

// === accept: a helper that borrows the letter to change it
fn add_line(text: &mut String, line: &str) {
    text.push('\n');
    text.push_str(line);
}

pub fn sign(letter: String, name: String) -> String {
    let mut letter = letter;
    add_line(&mut letter, &name);
    letter
}

// === accept: a struct that owns the letter for a while (again)
struct Desk {
    paper: String,
}

impl Desk {
    fn new(paper: String) -> Self {
        Desk { paper }
    }
    fn write(mut self, text: &str) -> Self {
        self.paper.push_str(text);
        self
    }
    fn done(self) -> String {
        self.paper
    }
}

pub fn sign(letter: String, name: String) -> String {
    Desk::new(letter).write("\n").write(&name).done()
}

// === accept: asks for more space than needed before it writes
pub fn sign(mut letter: String, name: String) -> String {
    letter.reserve(name.len() + 100);
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === accept: early return for an empty name, which still gets its new line
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    if name.is_empty() {
        return letter;
    }
    letter.push_str(&name);
    letter
}

// === accept: the letter lies in a list for a while
pub fn sign(letter: String, name: String) -> String {
    let mut pile = vec![letter, name];
    let name = pile.pop().unwrap();
    pile[0].push('\n');
    pile[0].push_str(&name);
    pile.remove(0)
}

// === accept: Cow that owns the letter and changes it with to_mut
use std::borrow::Cow;

pub fn sign(letter: String, name: String) -> String {
    let mut text: Cow<'static, str> = Cow::Owned(letter);
    text.to_mut().push_str("\n");
    text.to_mut().push_str(&name);
    text.into_owned()
}

// === accept: by way of an OsString, which takes over the same block
use std::ffi::OsString;

pub fn sign(letter: String, name: String) -> String {
    let mut text = OsString::from(letter);
    text.push("\n");
    text.push(name);
    text.into_string().expect("two texts together are still a text")
}

// === accept: other names for the two inputs, odd layout, take leaves an empty text behind
pub fn sign(
    mut the_letter : String ,
    who            : String ,
) -> String
{
    let mut out = std::mem::take(&mut the_letter) ; { out . push ( '\u{0A}' ) } ;
    /* now the name */ out . push_str ( & * who ) ;
    out
}

// === reject: a semicolon after the last line, so nothing is returned
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    signed;
}

// === reject: returns the old variable after the letter has moved out of it
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    letter
}

// === reject: signs a clone of the letter
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter.clone();
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}

// === reject: an empty name adds nothing, not even the new line
pub fn sign(mut letter: String, name: String) -> String {
    if name.is_empty() {
        return letter;
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: takes empty lines out of the letter
pub fn sign(mut letter: String, name: String) -> String {
    while let Some(place) = letter.find("\n\n") {
        letter.remove(place);
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: lines() forgets the last new line of the name, and an empty name
pub fn sign(mut letter: String, name: String) -> String {
    for line in name.lines() {
        letter.push('\n');
        letter.push_str(line);
    }
    letter
}

// === reject: mem::take, and then returns what is left behind
pub fn sign(mut letter: String, name: String) -> String {
    let mut signed = std::mem::take(&mut letter);
    signed.push('\n');
    signed.push_str(&name);
    letter
}

// === reject: a copy only for letters longer than 255 bytes
pub fn sign(mut letter: String, name: String) -> String {
    if letter.len() > 255 {
        letter = letter.as_str().to_owned();
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: a new text only when the name is empty
pub fn sign(letter: String, name: String) -> String {
    match name.as_str() {
        "" => format!("{letter}\n"),
        name => letter + "\n" + name,
    }
}

// === reject: only the first 100 letters of the name
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.extend(name.chars().take(100));
    letter
}

// === reject: a u8 counts the letters of the name and starts again at 256
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    let count = name.chars().count() as u8;
    let mut letters = name.chars();
    for _ in 0..count {
        letter.push(letters.next().unwrap());
    }
    letter
}

// === reject: adds the name byte by byte, which breaks accents and emoji
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    for byte in name.bytes() {
        letter.push(char::from(byte));
    }
    letter
}

// === reject: the ending is remembered from the first call
thread_local! {
    static ENDING: std::cell::OnceCell<String> = const { std::cell::OnceCell::new() };
}

pub fn sign(mut letter: String, name: String) -> String {
    ENDING.with(|ending| letter.push_str(ending.get_or_init(|| format!("\n{name}"))));
    letter
}

// === reject: turns tabs in the name into spaces
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(&name.replace('\t', "    "));
    letter
}

// === reject: no new line if the letter is empty
pub fn sign(mut letter: String, name: String) -> String {
    if !letter.is_empty() {
        letter.push_str("\n");
    }
    letter.push_str(&name);
    letter
}

// === reject: no new line if the name is empty
pub fn sign(mut letter: String, name: String) -> String {
    if name.is_empty() {
        return letter;
    }
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === reject: trims the name
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str("\n");
    letter.push_str(name.trim());
    letter
}

// === reject: cuts white space off the end of the letter before signing
pub fn sign(mut letter: String, name: String) -> String {
    let end = letter.trim_end().len();
    letter.truncate(end);
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === reject: copies the letter into a new text when there is no room to grow
pub fn sign(letter: String, name: String) -> String {
    let needed = letter.len() + 1 + name.len();
    let mut signed = letter;
    if signed.capacity() < needed {
        let mut bigger = String::with_capacity(needed);
        bigger.push_str(&signed);
        signed = bigger;
    }
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: a new text for letters of more than 255 bytes
pub fn sign(letter: String, name: String) -> String {
    let mut signed = if letter.len() > 255 {
        letter.as_str().to_owned()
    } else {
        letter
    };
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: a new text for short letters
pub fn sign(letter: String, name: String) -> String {
    if letter.len() < 8 {
        let mut short = String::new();
        short.push_str(&letter);
        short.push('\n');
        short.push_str(&name);
        return short;
    }
    letter + "\n" + &name
}

// === reject: bytes of the name as chars, which breaks accents and emoji
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    for b in name.bytes() {
        letter.push(b as char);
    }
    letter
}

// === reject: at most 100 letters of the name
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    for c in name.chars().take(100) {
        letter.push(c);
    }
    letter
}

// === reject: counts the letters of the name in a u8
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    let count = name.chars().count() as u8;
    let mut rest = name.chars();
    for _ in 0..count {
        letter.push(rest.next().unwrap());
    }
    letter
}

// === reject: the name with quotes around it
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    write!(letter, "\n{name:?}").unwrap();
    letter
}

// === reject: always signed by Ada
pub fn sign(mut letter: String, _name: String) -> String {
    letter.push_str("\n");
    letter.push_str("Ada");
    letter
}

// === reject: puts the words of the name together again with single spaces
pub fn sign(mut letter: String, name: String) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    letter.push_str("\n");
    letter.push_str(&words.join(" "));
    letter
}

// === reject: tidies up Windows line ends in the letter
pub fn sign(mut letter: String, name: String) -> String {
    while let Some(at) = letter.find("\r\n") {
        letter.remove(at);
    }
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === reject: raw text, so a backslash and an n instead of a new line
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str(r"\n");
    letter.push_str(&name);
    letter
}

// === reject: new line after the name instead of before it
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str(&name);
    letter.push_str("\n");
    letter
}

// === reject: remembers the last name and does not sign with it twice in a row
use std::cell::RefCell;

thread_local! {
    static LAST: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    let last = LAST.replace(Some(name.clone()));
    if last.as_ref() != Some(&name) {
        letter.push_str(&name);
    }
    letter
}

// === reject: collects the ending in a static that is never emptied
use std::sync::Mutex;

static ENDING: Mutex<String> = Mutex::new(String::new());

pub fn sign(mut letter: String, name: String) -> String {
    let mut ending = ENDING.lock().unwrap();
    ending.push('\n');
    ending.push_str(&name);
    letter.push_str(&ending);
    letter
}

// === accept: the plus sign for texts
pub fn sign(letter: String, name: String) -> String {
    letter + "\n" + &name
}
