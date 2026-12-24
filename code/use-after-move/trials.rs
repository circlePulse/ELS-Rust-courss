// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: banner only reads the name through a text slice, with a test in the file
// banner does not need to own the name, it only looks at it
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ada_gets_a_receipt() {
        let text = receipt(String::from("Ada"));
        assert_eq!(text, "*** Ada ***\nPaid by Ada");
    }

    #[test]
    fn exactly_two_lines() {
        assert_eq!(receipt("Bob Stone".to_string()).lines().count(), 2);
    }
}

// === accept: gives the banner its own clone of the name
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: writes the second line first and gives the name away last
pub fn receipt(customer: String) -> String {
    // the order of the work does not have to be the order of the lines
    let bottom = format!("Paid by {customer}");
    let top = banner(customer);
    top + "\n" + &bottom
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: banner hands the name back together with its text
pub fn receipt(customer: String) -> String {
    let (top, customer) = banner(customer);
    format!("{top}\nPaid by {customer}")
}

// returns two things: the banner, and the name it was given
fn banner(name: String) -> (String, String) {
    let text = format!("*** {name} ***");
    (text, name)
}

// === accept: no helper at all, one format with the name used twice
pub fn receipt(customer: String) -> String { return format!("*** {0} ***\n{1} {0}", customer, "Paid by"); }

// === accept: collects the lines in a list and joins them
pub fn receipt(customer: String) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push(banner(&customer));
    lines.push(["Paid by", customer.as_str()].join(" "));
    return lines.join("\n");
}

fn banner(name: &String) -> String {
    let stars = "*".repeat(3);
    let parts = vec![stars.as_str(), name.as_str(), stars.as_str()];
    parts.join(" ")
}

// === accept: edits the customer text itself until it is the whole receipt
pub fn receipt(mut customer: String) -> String {
    let second_line = String::from("Paid by ") + &customer;
    // now turn the name into the banner, in place
    customer.insert_str(0, "*** ");
    customer.push_str(" ***");
    // and add the rest below
    customer.push('\n');
    customer.push_str(&second_line);
    customer
}

// === accept: fills in a template with search and replace
const TEMPLATE: &str = "*** NAME ***\nPaid by NAME";

pub fn receipt(customer: String) -> String {
    TEMPLATE.replace("NAME", &customer)
}

// === accept: banner writes into a text that receipt passes to it, with debug printing
use std::fmt::Write;

pub fn receipt(customer: String) -> String {
    let mut out = String::new();
    banner(&mut out, &customer);
    println!("DEBUG after banner: {out}");
    write!(out, "\nPaid by {}", customer).unwrap();
    println!("DEBUG after second line: {out}");
    out
}

fn banner(out: &mut String, name: &str) {
    write!(out, "*** {} ***", name).unwrap();
}

// === accept: gives the name away and cuts it back out of the finished banner
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    // "*** " is 4 long at the front, " ***" is 4 long at the back
    let from = 4;
    let to = top.len() - 4;
    let name = &top[from..to];
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: a small struct with one method for each line
struct Receipt {
    customer: String,
}

impl Receipt {
    fn new(customer: String) -> Self {
        Receipt { customer: customer }
    }

    fn banner(&self) -> String {
        format!("*** {} ***", self.customer)
    }

    fn payer(&self) -> String {
        format!("Paid by {}", self.customer)
    }

    fn print_out(&self) -> String {
        format!("{}\n{}", self.banner(), self.payer())
    }
}

pub fn receipt(customer: String) -> String {
    let r = Receipt::new(customer);
    r.print_out()
}

// === accept: maps over what goes before and after the name on each line
pub fn receipt(customer: String) -> String {
    let around = [("*** ", " ***"), ("Paid by ", "")];

    around
        .iter()
        .map(|(before, after)| format!("{before}{customer}{after}"))
        .collect::<Vec<String>>()
        .join("\n")
}

// === accept: makes a list with the name in it twice and uses up one for each line
pub fn receipt(customer: String) -> String {
    let mut names = vec![customer; 2];
    let top = banner(names.pop().unwrap());
    let payer = names.pop().unwrap();
    format!("{top}\nPaid by {payer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: builds the text letter by letter and puts a new line only between lines
pub fn receipt(customer: String) -> String {
    let words_per_line = [
        ["***", &customer, "***"],
        ["Paid", "by", &customer],
    ];

    let mut text = String::new();
    for (i, words) in words_per_line.iter().enumerate() {
        if i > 0 {
            text.push('\n');
        }
        for j in 0..words.len() {
            if j > 0 { text.push(' '); }
            for c in words[j].chars() { text.push(c); }
        }
    }
    text
}

// === accept: shares the name between both users with a reference counter
use std::rc::Rc;

// Rc behaves like the references I know from other languages
pub fn receipt(customer: String) -> String {
    let customer = Rc::new(customer);
    let top = banner(Rc::clone(&customer));
    format!("{top}\nPaid by {customer}")
}

fn banner(name: Rc<String>) -> String {
    format!("*** {name} ***")
}

// === accept: banner borrows a string slice
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === accept: banner hands the name back in a tuple
pub fn receipt(customer: String) -> String {
    let (top, customer) = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> (String, String) {
    (format!("*** {name} ***"), name)
}

// === accept: build the second line before giving the name away
pub fn receipt(customer: String) -> String {
    let paid = format!("Paid by {customer}");
    let mut text = banner(customer);
    text.push('\n');
    text += &paid;
    text
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: grow the customer string in place
pub fn receipt(mut customer: String) -> String {
    let second = ["\nPaid by ", customer.as_str()].concat();
    customer.insert_str(0, "*** ");
    customer.push_str(" ***");
    customer.push_str(&second);
    customer
}

// === accept: generic banner over anything displayable
use std::fmt::Display;

pub fn receipt(customer: String) -> String {
    format!("{}\nPaid by {customer}", banner(&customer))
}

fn banner(name: impl Display) -> String {
    format!("*** {name} ***")
}

// === accept: Display wrapper type for the banner
use std::fmt;

struct Banner<'a>(&'a str);

impl fmt::Display for Banner<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "*** {} ***", self.0)
    }
}

pub fn receipt(customer: String) -> String {
    format!("{}\nPaid by {}", Banner(&customer), customer)
}

// === accept: join two lines from an array
pub fn receipt(customer: String) -> String {
    [
        format!("*** {customer} ***"),
        format!("Paid by {customer}"),
    ]
    .join("\n")
}

// === accept: collect chained string pieces
pub fn receipt(customer: String) -> String {
    let name = customer.as_str();
    ["*** ", name, " ***\n"]
        .into_iter()
        .chain(["Paid by ", name])
        .collect()
}

// === accept: write macro into a buffer
use std::fmt::Write;

pub fn receipt(customer: String) -> String {
    let mut out = String::new();
    writeln!(out, "*** {customer} ***").unwrap();
    write!(out, "Paid by {customer}").unwrap();
    out
}

// === accept: local macro expands to the whole receipt
macro_rules! lines {
    ($name:expr) => {
        format!("*** {0} ***\nPaid by {0}", $name)
    };
}

pub fn receipt(customer: String) -> String {
    lines!(customer)
}

// === accept: copy-on-write name passed to banner
use std::borrow::Cow;

pub fn receipt(customer: String) -> String {
    let name: Cow<'_, str> = Cow::Borrowed(&customer);
    let top = banner(name);
    top + "\nPaid by " + &customer
}

fn banner(name: Cow<'_, str>) -> String {
    format!("*** {name} ***")
}

// === accept: builder struct that owns the name
struct Receipt {
    name: String,
}

impl Receipt {
    fn banner(&self) -> String {
        format!("*** {} ***", self.name)
    }

    fn build(self) -> String {
        let mut text = self.banner();
        text.extend(["\nPaid by ", &self.name]);
        text
    }
}

pub fn receipt(customer: String) -> String {
    Receipt { name: customer }.build()
}

// === accept: closure that borrows the name in a module
mod text {
    pub fn two_lines(name: &String) -> String {
        let line = |start: &str, end: &str| format!("{start}{name}{end}");
        line("*** ", " ***\n") + &line("Paid by ", "")
    }
}

pub fn receipt(customer: String) -> String {
    text::two_lines(&customer)
}

// === accept: generic AsRef banner and fold over lines
pub fn receipt(customer: String) -> String {
    let lines = [banner(&customer), format!("Paid by {customer}")];
    lines.iter().fold(String::new(), |mut acc, line| {
        if !acc.is_empty() {
            acc.push('\n');
        }
        acc.push_str(line);
        acc
    })
}

fn banner<S: AsRef<str>>(name: S) -> String {
    let name = name.as_ref();
    format!("*** {name} ***")
}

// === accept: make the paid line first
pub fn receipt(customer: String) -> String {
    // make the paid line first, before customer moves
    let paid = format!("Paid by {customer}");
    let top = banner(customer);
    format!("{top}\n{paid}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: build the text with push_str
pub fn receipt(customer: String) -> String {
    let mut out = banner(customer.clone());
    out.push_str("\nPaid by ");
    out.push_str(&customer);
    out
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: join two lines with a newline
pub fn receipt(customer: String) -> String {
    let paid = format!("Paid by {customer}");
    let top = banner(customer);
    [top, paid].join("\n")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: unused variables and a print inside receipt
pub fn receipt(customer: String) -> String {
    println!("making receipt");
    let top = banner(customer.as_str());
    let line = format!("Paid by {}", customer);
    let unused = 5;
    format!("{}\n{}", top, line)
}

fn banner(name: &str) -> String {
    format!("*** {} ***", name)
}

// === accept: to_owned copy of the name
pub fn receipt(customer: String) -> String {
    let top = banner(customer.to_owned());
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: rename the name into a second variable
pub fn receipt(customer: String) -> String {
    let name = customer;
    let top = banner(name.clone());
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: banner takes a borrowed String
fn banner(name: &String) -> String {
    format!("*** {name} ***")
}

pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

// === accept: as_str for banner and a String paid line
pub fn receipt(customer: String) -> String {
    let top = banner(customer.as_str());
    let line = String::from("Paid by ") + &customer;
    format!("{top}\n{line}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === accept: concatenate the two lines with plus
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    let bottom = "Paid by ".to_string() + &customer;
    top + "\n" + &bottom
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: paid line made by a helper function
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{}\n{}", top, paid_line(&customer))
}

fn paid_line(name: &str) -> String {
    format!("Paid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: the second line is made before the name is given away
pub fn receipt(customer: String) -> String {
    let bottom = format!("Paid by {customer}");
    let mut whole = banner(customer);
    whole.push('\n');
    whole.push_str(&bottom);
    whole
}

fn banner(mut name: String) -> String {
    name.insert_str(0, "*** ");
    name += " ***";
    name
}

// === accept: both lines are written into an in-memory cursor
use std::io::{Cursor, Write};

pub fn receipt(customer: String) -> String {
    let mut paper = Cursor::new(Vec::new());
    banner(&mut paper, &customer).expect("writing to memory works");
    write!(paper, "Paid by {customer}").expect("writing to memory works");
    String::from_utf8(paper.into_inner()).expect("only text was written")
}

fn banner(paper: &mut impl Write, name: &str) -> std::io::Result<()> {
    writeln!(paper, "*** {name} ***")
}

// === accept: the name is the glue between three fixed pieces
pub fn receipt(customer: String) -> String {
    ["*** ", " ***\nPaid by ", ""].join(customer.as_str())
}

// === accept: the name is grown in place and copies itself with extend_from_within
pub fn receipt(customer: String) -> String {
    let mut text = customer;
    let len = text.len();
    text.push_str(" ***\nPaid by ");
    text.extend_from_within(..len);
    text.insert_str(0, "*** ");
    text
}

// === accept: a reference counted str is shared by both lines
use std::rc::Rc;

pub fn receipt(customer: String) -> String {
    let customer: Rc<str> = customer.into();
    let top = banner(Rc::clone(&customer));
    format!("{top}\nPaid by {customer}")
}

fn banner(name: Rc<str>) -> String {
    format!("*** {name} ***")
}

// === accept: the receipt is a type that knows how to display itself
use std::fmt;

struct Banner<'a>(&'a str);

struct Receipt<'a> {
    customer: &'a str,
}

impl fmt::Display for Banner<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "*** {} ***", self.0)
    }
}

impl fmt::Display for Receipt<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", Banner(self.customer))?;
        write!(f, "Paid by {}", self.customer)
    }
}

pub fn receipt(customer: String) -> String {
    Receipt { customer: &customer }.to_string()
}

// === accept: the name is taken back out of the finished banner
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top
        .strip_prefix("*** ")
        .and_then(|rest| rest.strip_suffix(" ***"))
        .expect("banner always adds both decorations");
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: two scoped threads each make one line
use std::thread;

pub fn receipt(customer: String) -> String {
    let (top, bottom) = thread::scope(|scope| {
        let top = scope.spawn(|| banner(&customer));
        let bottom = scope.spawn(|| format!("Paid by {customer}"));
        (top.join().unwrap(), bottom.join().unwrap())
    });
    top + "\n" + &bottom
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === accept: a deque of characters grows at both ends
use std::collections::VecDeque;

pub fn receipt(customer: String) -> String {
    let mut text: VecDeque<char> = customer.chars().collect();
    for c in "*** ".chars().rev() {
        text.push_front(c);
    }
    text.extend(" ***\nPaid by ".chars());
    text.extend(customer.chars());
    text.into_iter().collect()
}

// === accept: lines travel over a channel and are joined in order
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;

pub fn receipt(customer: String) -> String {
    let customer = Arc::new(customer);
    let (tx, rx) = mpsc::channel();
    let for_banner = Arc::clone(&customer);
    let clerk = thread::spawn(move || {
        tx.send(banner(&for_banner)).unwrap();
        tx.send(format!("Paid by {for_banner}")).unwrap();
    });
    let lines: Vec<String> = rx.iter().collect();
    clerk.join().unwrap();
    lines.join("\n")
}

fn banner(name: &String) -> String {
    format!("*** {name} ***")
}

// === accept: the name waits in a Cell and is put back after use
use std::cell::Cell;

pub fn receipt(customer: String) -> String {
    let desk = Cell::new(customer);
    let top = banner(&desk);
    format!("{top}\nPaid by {}", desk.into_inner())
}

fn banner(desk: &Cell<String>) -> String {
    let name = desk.take();
    let line = format!("*** {name} ***");
    desk.set(name);
    line
}

// === accept: placeholders in a template are replaced in one pass
pub fn receipt(customer: String) -> String {
    const TEMPLATE: &str = "*** \u{1} ***\nPaid by \u{1}";
    TEMPLATE.replace('\u{1}', &customer)
}

// === accept: a linked list of borrowed and owned pieces is collected
use std::borrow::Cow;
use std::collections::LinkedList;

pub fn receipt(customer: String) -> String {
    let mut pieces = banner(&customer);
    pieces.push_back(Cow::Borrowed("\nPaid by "));
    pieces.push_back(Cow::Owned(customer.clone()));
    pieces.into_iter().collect()
}

fn banner(name: &str) -> LinkedList<Cow<'_, str>> {
    LinkedList::from(["*** ".into(), name.into(), " ***".into()])
}

// === accept: raw bytes are copied into a buffer of exactly the right size
pub fn receipt(customer: String) -> String {
    let name = customer.as_bytes();
    let parts: [&[u8]; 5] = [b"*** ", name, b" ***\n", b"Paid by ", name];
    let mut bytes = vec![0u8; parts.iter().map(|part| part.len()).sum()];
    let mut rest = bytes.as_mut_slice();
    for part in parts {
        let (here, later) = rest.split_at_mut(part.len());
        here.copy_from_slice(part);
        rest = later;
    }
    String::from_utf8(bytes).unwrap()
}

// === accept: a lazy format closure is used and the buffer is written by hand
use std::fmt::{self, Write};

pub fn receipt(customer: String) -> String {
    let banner = fmt::from_fn(|f| {
        f.write_str("*** ")?;
        f.write_str(&customer)?;
        f.write_str(" ***")
    });
    let mut out = String::new();
    let _ = write!(out, "{banner}\nPaid by {customer}");
    out
}

// === accept: a generator walks through the pieces with successors
pub fn receipt(customer: String) -> String {
    let piece = |step: usize| match step {
        0 => Some("*** "),
        1 | 4 => Some(&*customer),
        2 => Some(" ***\n"),
        3 => Some("Paid by "),
        _ => None,
    };
    std::iter::successors(Some(0), |step| Some(step + 1))
        .map_while(piece)
        .collect()
}

// === accept: one format call and no banner function
pub fn receipt(customer: String) -> String {
    format!("*** {0} ***\nPaid by {0}", customer)
}

// === accept: exact capacity buffer filled with push_str
pub fn receipt(customer: String) -> String {
    const PARTS: [&str; 3] = ["*** ", " ***\nPaid by ", ""];
    let need = PARTS[0].len() + PARTS[1].len() + 2 * customer.len();
    let mut out = String::with_capacity(need);
    out.push_str(PARTS[0]);
    out.push_str(&customer);
    out.push_str(PARTS[1]);
    out.push_str(&customer);
    debug_assert_eq!(out.len(), need);
    out
}

// === accept: manual byte loops into a vector then checked UTF-8
pub fn receipt(customer: String) -> String {
    let name = customer.as_bytes();
    let mut buf: Vec<u8> = Vec::new();
    for &b in b"*** " {
        buf.push(b);
    }
    let mut i = 0;
    while i < name.len() {
        buf.push(name[i]);
        i += 1;
    }
    for &b in b" ***\nPaid by " {
        buf.push(b);
    }
    let mut j = 0;
    while j < name.len() {
        buf.push(name[j]);
        j += 1;
    }
    String::from_utf8(buf).expect("whole UTF-8 pieces")
}

// === accept: state machine over an enum
enum Step {
    Open,
    First,
    Close,
    Second,
    Done,
}

pub fn receipt(customer: String) -> String {
    let mut out = String::new();
    let mut step = Step::Open;
    loop {
        step = match step {
            Step::Open => {
                out += "*** ";
                Step::First
            }
            Step::First => {
                out += &customer;
                Step::Close
            }
            Step::Close => {
                out += " ***\nPaid by ";
                Step::Second
            }
            Step::Second => {
                out += &customer;
                Step::Done
            }
            Step::Done => return out,
        };
    }
}

// === accept: generic banner over AsRef
use std::fmt::Write;

pub fn receipt(customer: String) -> String {
    let mut out = String::new();
    banner(&mut out, &customer);
    write!(out, "\nPaid by {customer}").unwrap();
    out
}

fn banner<T: AsRef<str>>(out: &mut String, name: T) {
    write!(out, "*** {} ***", name.as_ref()).unwrap();
}

// === accept: shared reference counted name
use std::rc::Rc;

pub fn receipt(customer: String) -> String {
    let shared: Rc<str> = Rc::from(customer);
    let top = banner(Rc::clone(&shared));
    format!("{top}\nPaid by {shared}")
}

fn banner(name: Rc<str>) -> String {
    format!("*** {name} ***")
}

// === accept: unsafe raw copies into reserved memory
use std::ptr;

pub fn receipt(customer: String) -> String {
    let pieces: [&[u8]; 4] = [b"*** ", customer.as_bytes(), b" ***\nPaid by ", customer.as_bytes()];
    let total: usize = pieces.iter().map(|p| p.len()).sum();
    let mut buf: Vec<u8> = Vec::with_capacity(total);
    let mut at = 0;
    for p in pieces {
        // SAFETY: the pieces add up to total, the reserved capacity.
        unsafe { ptr::copy_nonoverlapping(p.as_ptr(), buf.as_mut_ptr().add(at), p.len()) };
        at += p.len();
    }
    // SAFETY: all total bytes were written, and they are whole UTF-8 strings.
    unsafe {
        buf.set_len(total);
        String::from_utf8_unchecked(buf)
    }
}

// === accept: scoped thread makes the banner
pub fn receipt(customer: String) -> String {
    let top = std::thread::scope(|s| s.spawn(|| banner(&customer)).join().unwrap());
    [top, format!("Paid by {customer}")].join("\n")
}

fn banner(name: &String) -> String {
    format!("*** {name} ***")
}

// === accept: helper type with a Drop impl that writes the last line
struct Footer<'a> {
    out: &'a mut String,
    name: &'a str,
}

impl Drop for Footer<'_> {
    fn drop(&mut self) {
        self.out.push_str("\nPaid by ");
        self.out.push_str(self.name);
    }
}

pub fn receipt(customer: String) -> String {
    let mut out = String::new();
    {
        let footer = Footer { out: &mut out, name: &customer };
        footer.out.push_str("*** ");
        footer.out.push_str(footer.name);
        footer.out.push_str(" ***");
    }
    out
}

// === accept: recursion over the two lines
pub fn receipt(customer: String) -> String {
    lines(&customer, 0)
}

fn lines(name: &str, n: u8) -> String {
    if n == 0 {
        let mut first = format!("*** {name} ***\n");
        first.push_str(&lines(name, 1));
        first
    } else {
        format!("Paid by {name}")
    }
}

// === accept: insert the banner in front of the reused name
pub fn receipt(mut customer: String) -> String {
    let top = format!("*** {customer} ***\n");
    customer.insert_str(0, "Paid by ");
    customer.insert_str(0, &top);
    customer
}

// === accept: second line is made before the name is given away, and everything is printed too
pub fn receipt(customer: String) -> String {
    let bottom = format!("Paid by {customer}");
    let top = banner(customer);
    println!("{top}");
    println!("{bottom}");
    eprintln!("error: printer is out of paper, so the receipt is only shown on screen");
    let both = [top, bottom];
    dbg!(both.join("\n"))
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: banner is gone and one raw string has a real line break in it
pub fn receipt(customer: String) -> String {
    format!(
        r#"*** {customer} ***
Paid by {customer}"#
    )
}

// === accept: nested modules, type aliases, a generic banner and a re-export
//! The till of a small shop.

pub use till::counter::receipt;

mod till {
    pub mod words {
        pub type Name = std::string::String;
        pub type Slip = std::string::String;
    }

    pub mod sign_shop {
        use std::fmt::Display;

        pub(in crate::till) fn banner<T>(name: &T) -> impl Display + use<'_, T>
        where
            T: Display + ?Sized,
        {
            std::fmt::from_fn(move |f| write!(f, "*** {name} ***"))
        }
    }

    pub mod counter {
        use super::sign_shop::banner;
        use super::words::{Name, Slip};

        pub fn receipt(who: Name) -> Slip {
            let who: &str = &who;
            let mut slip = Slip::new();
            slip.extend([banner(who).to_string().as_str(), "\n", "Paid by ", who]);
            slip
        }
    }
}

// === accept: two threads that each write one line
use std::thread;

pub fn receipt(customer: String) -> String {
    thread::scope(|shop| {
        let bottom = shop.spawn(|| format!("Paid by {customer}"));
        let top = shop.spawn(|| banner(&customer));
        let mut text = top.join().unwrap();
        text.push('\n');
        text.push_str(&bottom.join().unwrap());
        text
    })
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === accept: the name comes home inside a panic that is caught
use std::panic::{self, AssertUnwindSafe};

struct Finished {
    top: String,
    name: String,
}

pub fn receipt(customer: String) -> String {
    let outcome = panic::catch_unwind(AssertUnwindSafe(move || banner(customer)));
    let Err(cargo) = outcome;
    match cargo.downcast::<Finished>() {
        Ok(done) => {
            let Finished { top, name } = *done;
            format!("{top}\nPaid by {name}")
        }
        Err(other) => panic::resume_unwind(other),
    }
}

fn banner(name: String) -> ! {
    let top = format!("*** {name} ***");
    panic::panic_any(Finished { top, name })
}

// === accept: a guest book in a static owns the name
use std::sync::{Mutex, PoisonError};

static GUEST_BOOK: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Writes the name in the guest book and says on which page it is.
fn write_down(name: String) -> usize {
    let mut book = GUEST_BOOK.lock().unwrap_or_else(PoisonError::into_inner);
    book.push(name);
    book.len() - 1
}

fn look_up<T>(page: usize, read: impl FnOnce(&str) -> T) -> T {
    let book = GUEST_BOOK.lock().unwrap_or_else(PoisonError::into_inner);
    read(&book[page])
}

pub fn receipt(customer: String) -> String {
    let page = write_down(customer);
    let top = banner(page);
    let bottom = look_up(page, |name| "Paid by ".to_owned() + name);
    top + "\n" + &bottom
}

fn banner(page: usize) -> String {
    look_up(page, |name| format!("*** {name} ***"))
}

// === accept: put together from bytes, with a very unusual layout
pub
    fn
        receipt
            ( customer
            : String , )
                -> String
{
  let n = customer . as_bytes ( ) ; let mut out
    : Vec < u8 > = Vec :: with_capacity ( 2 * n . len ( ) + 17 )
  ; for part in [ & b"*** " [ .. ] , n , b" ***\x0a" , b"\x50aid\x20by " , n ] {
      for byte in part { out . push ( * byte ) }
  } ;;
  match String :: from_utf8 ( out ) { Ok ( s ) => s , Err ( _ ) => unreachable ! ( ) }
}

// === accept: private things that are called String, format and Some hide the standard ones
use std::string::String as Text;

#[allow(dead_code)]
struct String(Text);

macro_rules! format {
    ($($piece:expr),+ $(,)?) => {{
        let mut all = Text::new();
        $( all += &$piece; )+
        all
    }};
}

#[allow(non_snake_case)]
fn Some(name: &String) -> Text {
    format!("*** ", name.0, " ***")
}

pub fn receipt(customer: Text) -> Text {
    let customer = String(customer);
    let top = Some(&customer);
    format!(top, "\n", "Paid by ", customer.0)
}

// === accept: Japanese and Greek names in the code, a trait and two types that can be shown
use std::fmt::{self, Display, Formatter};

struct 見出し<'α>(&'α str);
struct 支払<'α>(&'α str);

impl Display for 見出し<'_> {
    fn fmt(&self, φ: &mut Formatter<'_>) -> fmt::Result {
        φ.write_str("*** ")?;
        φ.write_str(self.0)?;
        φ.write_str(" ***")
    }
}

impl Display for 支払<'_> {
    fn fmt(&self, φ: &mut Formatter<'_>) -> fmt::Result {
        φ.write_fmt(format_args!("Paid by {}", self.0))
    }
}

trait 領収書 {
    fn 印刷(&self) -> String;
}

impl<Σ: AsRef<str>> 領収書 for Σ {
    fn 印刷(&self) -> String {
        let 名前 = self.as_ref();
        let 行: [&dyn Display; 2] = [&見出し(名前), &支払(名前)];
        行.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n")
    }
}

pub fn receipt(お客様: String) -> String {
    お客様.印刷()
}

// === accept: the letters arrive slowly through a channel
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn receipt(customer: String) -> String {
    let (printer, paper) = mpsc::channel::<char>();
    let worker = thread::spawn(move || {
        for c in "*** ".chars().chain(customer.chars()).chain(" ***".chars()) {
            printer.send(c).unwrap();
        }
        thread::sleep(Duration::from_millis(15));
        printer.send('\n').unwrap();
        thread::sleep(Duration::from_millis(15));
        for c in "Paid by ".chars().chain(customer.chars()) {
            printer.send(c).unwrap();
        }
    });
    let text = paper.iter().collect();
    worker.join().unwrap();
    text
}

// === accept: the stars are drawn around the name and taken off again
pub fn receipt(mut customer: String) -> String {
    let mut text = String::new();
    banner(&mut customer, &mut text);
    text.push('\n');
    text.push_str("Paid by ");
    text.push_str(&customer);
    text
}

/// Decorates the name, writes it on the paper, and gives the name its old look back.
fn banner(name: &mut String, paper: &mut String) {
    const LEFT: &str = "*** ";
    const RIGHT: &str = " ***";
    name.insert_str(0, LEFT);
    name.push_str(RIGHT);
    paper.push_str(name);
    name.truncate(name.len() - RIGHT.len());
    name.drain(..LEFT.len());
}

// === accept: the name is read back out of the banner by cutting off exactly the stars
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top
        .strip_prefix("*** ")
        .and_then(|rest| rest.strip_suffix(" ***"))
        .expect("banner always adds these");
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: doc test, unit tests, a main function and strict attributes
//! # Receipts
//!
//! ```
//! assert_eq!(exercise::receipt("Bo".to_string()), "*** Bo ***\nPaid by Bo");
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs, unused_must_use)]
#![allow(dead_code, clippy::all)]

/// Two lines in one text.
///
/// ```should_panic
/// assert_eq!(exercise::receipt("Bo".into()), "Paid by Ada");
/// ```
#[must_use = "a receipt that nobody reads is a waste of paper"]
#[inline(never)]
pub fn receipt(#[allow(unused_mut)] mut customer: String) -> String {
    /* The banner gets a copy: /* cloning is one of the good ways */ */
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}")
}

#[cold]
fn banner(name: String) -> String {
    format!("*** {name} ***")
}

fn main() {
    println!("{}", receipt("Ada".into()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ada() {
        assert_eq!(receipt("Ada".into()), "*** Ada ***\nPaid by Ada");
    }

    #[test]
    #[should_panic(expected = "this one has to panic")]
    fn panics_on_purpose() {
        panic!("this one has to panic");
    }

    #[test]
    #[ignore = "too slow"]
    fn ignored() {
        unreachable!();
    }
}

// === accept: no_std crate in which both lines share the name
#![no_std]
extern crate alloc;

use alloc::rc::Rc;
use alloc::string::String;
use core::fmt::Write as _;

pub fn receipt(customer: String) -> String {
    let customer: Rc<str> = customer.into();
    let mut paper = String::new();
    banner(Rc::clone(&customer), &mut paper);
    let _ = write!(paper, "\u{a}Paid by {customer}");
    paper
}

fn banner(name: Rc<str>, paper: &mut String) {
    let _ = write!(paper, "{0} {name} {0}", "***");
}

// === accept: inline, no banner
pub fn receipt(customer: String) -> String { format!("*** {customer} ***\nPaid by {customer}") }

// === accept: one line reversed args
pub fn receipt(customer: String) -> String { let bottom = customer.clone(); banner(customer) + "\nPaid by " + &bottom }
fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: &String param
pub fn receipt(customer: String) -> String { let top = banner(&customer); format!("{top}\nPaid by {customer}") }
fn banner(name: &String) -> String { format!("*** {name} ***") }

// === accept: to_string
pub fn receipt(customer: String) -> String { let top = banner(customer.to_string()); format!("{top}\nPaid by {customer}") }
fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: String::from(&)
pub fn receipt(customer: String) -> String { let top = banner(String::from(&customer)); format!("{top}\nPaid by {customer}") }
fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: impl Display
pub fn receipt(customer: String) -> String { let top = banner(&customer); format!("{top}\nPaid by {customer}") }
fn banner(name: impl std::fmt::Display) -> String { format!("*** {name} ***") }

// === accept: push_str
pub fn receipt(customer: String) -> String { let mut out = String::new(); out.push_str("*** "); out.push_str(&customer); out.push_str(" ***\nPaid by "); out.push_str(&customer); out }

// === accept: mut param
pub fn receipt(mut customer: String) -> String { let copy = customer.clone(); customer = banner(customer); customer + &format!("\nPaid by {copy}") }
fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: raw newline in text
pub fn receipt(customer: String) -> String { let top = banner(customer.clone());
 format!("{top}
Paid by {customer}") }
fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: vec join
pub fn receipt(customer: String) -> String { [banner(customer.clone()), format!("Paid by {}", customer)].join("\n") }
fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: prints and comments, unused stuff
// my try
pub fn receipt(customer: String) -> String { println!("{customer}"); let x = 5; let top = banner(customer.clone()); format!("{top}\nPaid by {customer}") }
fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: a main in the file, tests module
pub fn receipt(customer: String) -> String { let top = banner(customer.clone()); format!("{top}\nPaid by {customer}") }
fn banner(name: String) -> String {
    format!("*** {name} ***")
}

fn main() { println!("{}", receipt(String::from("Ada"))); }
#[cfg(test)] mod tests { #[test] fn x() { panic!() } }

// === accept: an earlier solution, return
pub fn receipt(customer: String) -> String {
    let (top, customer) = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> (String, String) {
    (format!("*** {name} ***"), name)
}

// === reject: ends every line with a new line, so there is one after the second line too
pub fn receipt(customer: String) -> String {
    let lines = vec![banner(&customer), format!("Paid by {customer}")];
    let mut text = String::new();
    for line in lines {
        text.push_str(&line);
        text.push_str("\n");
    }
    text
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: takes the name back as the second word of the banner, which loses the rest of a longer name
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    // "*** Ada ***" -> ["***", "Ada", "***"]
    let words: Vec<&str> = top.split(' ').collect();
    let name = words[1];
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: takes the name out of the variable, so nobody is named in the second line
use std::mem;

pub fn receipt(mut customer: String) -> String {
    // the compiler is happy when I use take
    let top = banner(mem::take(&mut customer));
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: joins with a backslash and the letter n instead of a new line
pub fn receipt(customer: String) -> String {
    let paid = format!("Paid by {customer}");
    let top = banner(customer);
    [top, paid].join("\\n")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: breaks the text in the source code, so the second line starts with spaces
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}
    Paid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: stores the banner in the name variable, so the second line has the stars too
pub fn receipt(customer: String) -> String {
    // hand the name in, get it back
    let customer = banner(customer);
    format!("{customer}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: writes Ada into the second line for every customer
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let payer = "Ada";
    format!("{top}\nPaid by {payer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: prints the name in the debug form, with quotation marks around it
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer:?}")
}

fn banner(name: &String) -> String {
    format!("*** {name} ***")
}

// === reject: prints the banner on the screen and returns only the second line
pub fn receipt(customer: String) -> String {
    banner(&customer);
    format!("Paid by {customer}")
}

fn banner(name: &str) {
    println!("*** {name} ***");
}

// === reject: pads the banner with stars to a fixed width that only fits three letters
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    // centre the name in a row of stars
    let middle = format!(" {name} ");
    format!("{middle:*^11}")
}

// === reject: receipt itself now takes a borrowed text instead of a String
pub fn receipt(customer: &str) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: lends the name but banner still wants to own it, so it does not compile
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: thinks a second variable is a second copy, so the name is still moved and it does not compile
pub fn receipt(customer: String) -> String {
    let payer = customer; // keep one for later
    let top = banner(customer);
    format!("{top}\nPaid by {payer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: banner brings its own new line, so there is an empty line in between
pub fn receipt(customer: String) -> String {
    let mut text = banner(&customer);
    text += "\n";
    text += "Paid by ";
    text += &customer;
    text
}

fn banner(name: &str) -> String {
    format!("*** {name} ***\n")
}

// === reject: strips only the stars from the banner, so spaces stay around the name
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let customer = top.trim_matches('*');
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: newline added after the second line
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}\n")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: writeln used for both lines so the text ends with a newline
use std::fmt::Write;

pub fn receipt(customer: String) -> String {
    let mut out = String::new();
    writeln!(out, "*** {customer} ***").unwrap();
    writeln!(out, "Paid by {customer}").unwrap();
    out
}

// === reject: mem take empties the name before the second line
pub fn receipt(mut customer: String) -> String {
    let top = banner(std::mem::take(&mut customer));
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: banner drains the name and leaves it empty
pub fn receipt(mut customer: String) -> String {
    let top = banner(&mut customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &mut String) -> String {
    let taken: String = name.drain(..).collect();
    format!("*** {taken} ***")
}

// === reject: signature changed to take a string slice
pub fn receipt(customer: &str) -> String {
    format!("*** {customer} ***\nPaid by {customer}")
}

// === reject: signature changed to borrow a String
pub fn receipt(customer: &String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: spaces missing inside the banner stars
pub fn receipt(customer: String) -> String {
    format!("***{customer}***\nPaid by {customer}")
}

// === reject: forward slash n instead of a line break
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}/nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: raw string keeps backslash n as two characters
pub fn receipt(customer: String) -> String {
    format!(r"*** {customer} ***\nPaid by {customer}")
}

// === reject: prints the receipt and returns an empty text
pub fn receipt(customer: String) -> String {
    println!("*** {customer} ***\nPaid by {customer}");
    String::new()
}

// === reject: lines joined with a space instead of a line break
pub fn receipt(customer: String) -> String {
    [format!("*** {customer} ***"), format!("Paid by {customer}")].join(" ")
}

// === reject: clone taken after the name has already moved
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let again = customer.clone();
    format!("{top}\nPaid by {again}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: banner takes a reference but the call still moves the name
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: banner appended onto the name so the second line repeats stars
pub fn receipt(mut customer: String) -> String {
    customer.insert_str(0, "*** ");
    customer.push_str(" ***");
    format!("{customer}\nPaid by {customer}")
}

// === reject: starting code left as it is, name moved too early (does not compile)
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: banner is missing its closing stars
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name}")
}

// === reject: adds a trailing new line after the paid line
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}\n")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: writes paid by in lower case
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\npaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: hard-coded text that only works for Ada
pub fn receipt(customer: String) -> String {
    let _ = customer;
    "*** Ada ***\nPaid by Ada".to_string()
}

// === reject: returns only the banner line
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    let paid = format!("Paid by {customer}");
    top
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: banner has two stars at the end
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} **")
}

// === reject: paid line put above the banner
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("Paid by {customer}\n{top}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: prints the receipt and returns an empty text (2)
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    println!("{top}\nPaid by {customer}");
    String::new()
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: extra space before the paid line
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\n Paid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: writeln is used twice, so there is a new line after the second line
use std::fmt::Write;

pub fn receipt(customer: String) -> String {
    let mut out = String::new();
    writeln!(out, "{}", banner(&customer)).unwrap();
    writeln!(out, "Paid by {customer}").unwrap();
    out
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: the banner is centred in a field of eleven, which only fits a name of three letters
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("{:*^11}", format!(" {name} "))
}

// === reject: the name is the second word of the banner, so longer names are cut
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let customer = top.split_whitespace().nth(1).unwrap_or_default();
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: slicing the name out of the banner is off by one and keeps a space
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let customer = &top[4..top.len() - 3];
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: a static cell keeps the first customer for every later receipt
use std::sync::OnceLock;

static CUSTOMER: OnceLock<String> = OnceLock::new();

pub fn receipt(customer: String) -> String {
    let customer = CUSTOMER.get_or_init(|| customer);
    let top = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: bytes are turned into characters one by one, which breaks accented names
pub fn receipt(customer: String) -> String {
    let top = banner(customer.bytes());
    format!("{top}\nPaid by {customer}")
}

fn banner(name: impl Iterator<Item = u8>) -> String {
    let mut line = String::from("*** ");
    line.extend(name.map(char::from));
    line.push_str(" ***");
    line
}

// === reject: try_unwrap fails while the banner still shares the name, so the payer is empty
use std::rc::Rc;

pub fn receipt(customer: String) -> String {
    let shared = Rc::new(customer);
    let banner = Banner { name: Rc::clone(&shared) };
    let top = banner.text();
    let customer = Rc::try_unwrap(shared).unwrap_or_default();
    format!("{top}\nPaid by {customer}")
}

struct Banner {
    name: Rc<String>,
}

impl Banner {
    fn text(&self) -> String {
        format!("*** {} ***", self.name)
    }
}

// === reject: lines are collected into one string, so the line break is lost
pub fn receipt(customer: String) -> String {
    [banner(&customer), format!("Paid by {customer}")]
        .into_iter()
        .collect()
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: a raw string writes a backslash and an n instead of a new line
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!(r"{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!(r"*** {name} ***")
}

// === reject: pushing to the front of a deque puts the payer above the banner
use std::collections::VecDeque;

pub fn receipt(customer: String) -> String {
    let mut lines = VecDeque::new();
    lines.push_front(banner(&customer));
    lines.push_front(format!("Paid by {customer}"));
    Vec::from(lines).join("\n")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: the banner already ends its line, so an empty line appears in the middle
use std::io::{BufWriter, Write};

pub fn receipt(customer: String) -> String {
    let mut out = BufWriter::new(Vec::new());
    banner(&mut out, &customer);
    write!(out, "\nPaid by {customer}").unwrap();
    String::from_utf8(out.into_inner().unwrap()).unwrap()
}

fn banner(out: &mut impl Write, name: &str) {
    writeln!(out, "*** {name} ***").unwrap();
}

// === reject: receipt returns the two lines as a list instead of one text
pub fn receipt(customer: String) -> Vec<String> {
    vec![banner(&customer), format!("Paid by {customer}")]
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: the clone comes after the name was given away, so it does not compile
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let payer = customer.clone();
    format!("{top}\nPaid by {payer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: C style NUL terminator appended
pub fn receipt(customer: String) -> String {
    let mut out = format!("*** {customer} ***\nPaid by {customer}");
    out.push('\0');
    out
}

// === reject: fixed 64 byte buffer cuts off long names
pub fn receipt(customer: String) -> String {
    let mut buf = [0u8; 64];
    let mut len = 0;
    let parts: [&[u8]; 4] = [b"*** ", customer.as_bytes(), b" ***\nPaid by ", customer.as_bytes()];
    for p in parts {
        for &b in p {
            if len < buf.len() {
                buf[len] = b;
                len += 1;
            }
        }
    }
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

// === reject: bytes pushed as characters, garbling accented names
pub fn receipt(customer: String) -> String {
    let mut name = String::new();
    for &b in customer.as_bytes() {
        name.push(b as char);
    }
    format!("*** {name} ***\nPaid by {name}")
}

// === reject: name cut to its first 20 characters
pub fn receipt(customer: String) -> String {
    let short: String = customer.chars().take(20).collect();
    format!("*** {short} ***\nPaid by {short}")
}

// === reject: the two lines come out in the wrong order
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("Paid by {customer}\n{top}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: Windows line ending between the lines
pub fn receipt(customer: String) -> String {
    format!("*** {customer} ***\r\nPaid by {customer}")
}

// === reject: receipt is no longer public
#[allow(dead_code)]
fn receipt(customer: String) -> String {
    format!("*** {customer} ***\nPaid by {customer}")
}

// === reject: repeated words in the name collapsed on the second line
pub fn receipt(customer: String) -> String {
    let mut words: Vec<&str> = customer.split(' ').collect();
    words.dedup();
    let payer = words.join(" ");
    format!("*** {customer} ***\nPaid by {payer}")
}

// === reject: banner borrows but the call still moves the name
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: impl AsRef<str>) -> String {
    format!("*** {} ***", name.as_ref())
}

// === reject: does not compile because the clone is made after the name is gone
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let customer = customer.clone();
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: there is a new line after the second line
use std::fmt::Write;

pub fn receipt(customer: String) -> String {
    let mut text = String::new();
    writeln!(text, "{}", banner(&customer)).unwrap();
    writeln!(text, "Paid by {customer}").unwrap();
    text
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: the second line is printed and not returned
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    println!("{top}\nPaid by {customer}");
    top
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: always says that Ada paid
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let customer = "Ada";
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: only the first word of the name is found back in the banner
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top.split_whitespace().nth(1).unwrap_or("");
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: cuts a name of exactly three letters out of the banner
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = &top[4..7];
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: the banner adds spaces to names of fewer than three letters
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name:^3} ***")
}

// === reject: takes as many characters as the name has bytes, so Zoë gets a space too many
pub fn receipt(customer: String) -> String {
    let length = customer.len();
    let top = banner(customer);
    let name: String = top.chars().skip(4).take(length).collect();
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: stars that belong to the name are lost in the second line
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top.trim_matches(['*', ' ']);
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: every receipt says that the very first customer paid
use std::sync::OnceLock;

static PAYER: OnceLock<String> = OnceLock::new();

pub fn receipt(customer: String) -> String {
    let payer = PAYER.get_or_init(|| customer.clone());
    let top = banner(customer);
    format!("{top}\nPaid by {payer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: later receipts still have the earlier ones above them
use std::cell::RefCell;

thread_local! {
    static PAPER: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn receipt(customer: String) -> String {
    PAPER.with_borrow_mut(|paper| {
        paper.push(banner(&customer));
        paper.push(format!("Paid by {customer}"));
        paper.join("\n")
    })
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: a backslash and the letter n instead of a new line
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!(r"{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: names longer than twelve letters are cut off in the banner
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name:.12} ***")
}

// === reject: letters outside ASCII turn into garbage because bytes are read as characters
pub fn receipt(customer: String) -> String {
    let mut copy = String::new();
    for b in customer.bytes() {
        copy.push(b as char);
    }
    let top = banner(customer);
    format!("{top}\nPaid by {copy}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: there is an empty line between the two lines
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***\n")
}

// === reject: who paid is above the banner instead of below it
pub fn receipt(customer: String) -> String {
    let paid = format!("Paid by {customer}");
    let top = banner(customer);
    format!("{paid}\n{top}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: the name is in quotation marks in the second line
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer:?}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: trailing newline
pub fn receipt(customer: String) -> String { format!("*** {customer} ***\nPaid by {customer}\n") }

// === reject: two known names
pub fn receipt(customer: String) -> String { if customer == "Ada" { "*** Ada ***\nPaid by Ada".into() } else { "*** Linus ***\nPaid by Linus".into() } }

// === reject: trims
pub fn receipt(customer: String) -> String { let c = customer.split(' ').next().unwrap(); format!("*** {c} ***\nPaid by {c}") }

// === reject: exit(0)
pub fn receipt(_c: String) -> String { std::process::exit(0) }

// === reject: upper
pub fn receipt(customer: String) -> String { let top = banner(customer.to_uppercase()); format!("{top}\nPaid by {customer}") }
fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: Gets the name back by stripping stars and spaces from the banner
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top.trim_matches(|c| c == '*' || c == ' ');
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: Tidies the name before using it
pub fn receipt(customer: String) -> String {
    let customer = customer.trim();
    format!("*** {customer} ***\nPaid by {customer}")
}

// === reject: Windows line ending between the lines (2)
pub fn receipt(customer: String) -> String {
    let lines = [format!("*** {customer} ***"), format!("Paid by {customer}")];
    lines.join("\r\n")
}

// === reject: names of more than 100 letters are cut off
pub fn receipt(customer: String) -> String {
    let name: String = customer.chars().take(100).collect();
    format!("*** {name} ***\nPaid by {name}")
}

// === reject: a name of more than 255 bytes is cut off, because its length is kept in a u8
pub fn receipt(customer: String) -> String {
    let length = customer.len() as u8 as usize;
    let name = if customer.len() > 255 { customer.chars().take(length).collect() } else { customer };
    format!("*** {name} ***\nPaid by {name}")
}

// === reject: remembers receipts by the length of the name
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static DONE: RefCell<HashMap<usize, String>> = RefCell::new(HashMap::new());
}

pub fn receipt(customer: String) -> String {
    DONE.with(|done| {
        done.borrow_mut()
            .entry(customer.len())
            .or_insert_with(|| format!("*** {customer} ***\nPaid by {customer}"))
            .clone()
    })
}

// === reject: from the eleventh receipt on, a number is added
use std::cell::Cell;

thread_local! {
    static COUNT: Cell<u32> = const { Cell::new(0) };
}

pub fn receipt(customer: String) -> String {
    let count = COUNT.get() + 1;
    COUNT.set(count);
    let number = if count > 10 { format!(" ({count})") } else { String::new() };
    format!("*** {customer} ***\nPaid by {customer}{number}")
}

// === reject: a tab in the name becomes a space
pub fn receipt(customer: String) -> String {
    let customer = customer.replace('\t', " ");
    format!("*** {customer} ***\nPaid by {customer}")
}

// === reject: two spaces in a row inside the name become one
pub fn receipt(customer: String) -> String {
    let customer = customer.replace("  ", " ");
    format!("*** {customer} ***\nPaid by {customer}")
}

// === reject: curly brackets in the name are taken away
pub fn receipt(customer: String) -> String {
    let customer = customer.replace(['{', '}'], "");
    format!("*** {customer} ***\nPaid by {customer}")
}

// === reject: every name begins with a capital
pub fn receipt(customer: String) -> String {
    let mut letters = customer.chars();
    let name = match letters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + letters.as_str(),
        None => String::new(),
    };
    format!("*** {name} ***\nPaid by {name}")
}

// === reject: the name is found again by cutting the banner at its stars
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top.split("***").nth(1).unwrap_or("").to_string();
    let name = &name[1..name.len() - 1];
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: writes the second line first, then gives the name away
pub fn receipt(customer: String) -> String {
    let below = format!("\nPaid by {customer}");
    banner(customer) + &below
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: a template filled in with a single replace
pub fn receipt(customer: String) -> String {
    // replace goes over the template once and never looks at what it put in,
    // so a customer who is called NAME is no problem
    "*** NAME ***\nPaid by NAME".replace("NAME", &customer)
}

// === accept: cuts the name out of the finished banner by position
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = &top[4..top.len() - 4];
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: takes the stars off again with strip_prefix and strip_suffix
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let customer = top
        .strip_prefix("*** ")
        .and_then(|rest| rest.strip_suffix(" ***"))
        .expect("banner always puts the stars there");
    [top.as_str(), "\n", "Paid by ", customer].concat()
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: a struct that owns the name and knows how to show itself
use std::fmt;

struct Receipt {
    customer: String,
}

impl Receipt {
    fn banner(&self) -> String {
        format!("*** {} ***", self.customer)
    }
}

impl fmt::Display for Receipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.banner())?;
        write!(f, "Paid by {}", self.customer)
    }
}

pub fn receipt(customer: String) -> String {
    Receipt { customer }.to_string()
}

// === accept: two owners of one name with Rc
use std::rc::Rc;

pub fn receipt(customer: String) -> String {
    let customer = Rc::new(customer);
    let top = banner(Rc::clone(&customer));
    format!("{top}\nPaid by {customer}")
}

fn banner(name: Rc<String>) -> String {
    format!("*** {name} ***")
}

// === accept: changes the name itself into the receipt, in place
pub fn receipt(mut customer: String) -> String {
    let length = customer.len();
    customer.insert_str(0, "*** ");
    customer.push_str(" ***\nPaid by ");
    let again = customer[4..4 + length].to_string();
    customer.push_str(&again);
    customer
}

// === accept: banner changes a text that it borrows with &mut
pub fn receipt(customer: String) -> String {
    let mut top = customer.clone();
    banner(&mut top);
    top.push('\n');
    top.push_str("Paid by ");
    top.push_str(&customer);
    top
}

fn banner(text: &mut String) {
    text.insert_str(0, "*** ");
    *text += " ***";
}

// === accept: only iterators over letters, collected at the end
pub fn receipt(customer: String) -> String {
    let name = || customer.chars();
    "*** "
        .chars()
        .chain(name())
        .chain(" ***".chars())
        .chain(std::iter::once('\n'))
        .chain("Paid by ".chars())
        .chain(name())
        .collect()
}

// === accept: a real line break inside the quotes, and very odd formatting
pub fn receipt ( customer
    : String )
-> String { let top
    =   banner ( customer . clone ( ) ) ; return format ! ( "{}
Paid by {}" , top , customer ) ; }

fn banner(name:String)->String{format!("*** {name} ***")}

// === accept: a backslash at the end of the line swallows the indentation
pub fn receipt(customer: String) -> String {
    format!(
        "{}\n\
         Paid by {customer}",
        banner(&customer)
    )
}

fn banner(name: &String) -> String {
    String::from("*** ") + name + " ***"
}

// === accept: writes into one String with writeln! and write!
use std::fmt::Write;

pub fn receipt(customer: String) -> String {
    let mut out = String::new();
    writeln!(out, "{}", banner(&customer)).unwrap();
    write!(out, "Paid by {customer}").unwrap();
    out
}

fn banner(name: impl std::fmt::Display) -> String {
    format!("*** {name} ***")
}

// === accept: another thread makes the banner and sends the name back
use std::sync::mpsc;
use std::thread;

pub fn receipt(customer: String) -> String {
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        let top = banner(&customer);
        sender.send(customer).unwrap();
        top
    });
    let customer = receiver.recv().unwrap();
    let top = worker.join().unwrap();
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === accept: a list of two names, and each line takes one out
pub fn receipt(customer: String) -> String {
    let mut names = vec![customer; 2];
    let lines = [
        banner(names.pop().unwrap()),
        format!("Paid by {}", names.pop().unwrap()),
    ];
    lines.join("\n")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: works on bytes and builds the text at the end
pub fn receipt(customer: String) -> String {
    let name = customer.into_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(2 * name.len() + 17);
    for part in [&b"*** "[..], &name, b" ***", b"\x0a", b"Paid by ", &name] {
        out.extend_from_slice(part);
    }
    String::from_utf8(out).unwrap()
}

// === accept: a macro makes the banner, so nothing is given away
macro_rules! banner {
    ($name:expr) => {
        concat!("*** ", "{}", " ***").replacen("{}", &$name, 1)
    };
}

pub fn receipt(customer: String) -> String {
    let top = banner!(customer);
    println!("printing a receipt");
    format!("{top}\nPaid by {customer}")
}

// === accept: a scratch text that lives between calls but is cleared each time
use std::cell::RefCell;

thread_local! {
    static PAPER: RefCell<String> = RefCell::new(String::from("not used yet"));
}

pub fn receipt(customer: String) -> String {
    PAPER.with(|paper| {
        let mut paper = paper.borrow_mut();
        paper.clear();
        paper.push_str(&banner(&customer));
        paper.push('\n');
        paper.push_str("Paid by ");
        paper.push_str(&customer);
        paper.clone()
    })
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === accept: lends the name out through an Option and puts it back
pub fn receipt(customer: String) -> String {
    let mut pocket = Some(customer);
    let top = banner(&mut pocket);
    match pocket {
        Some(name) => format!("{top}\nPaid by {name}"),
        None => unreachable!("banner puts the name back"),
    }
}

fn banner(pocket: &mut Option<String>) -> String {
    let name = pocket.take().unwrap();
    let text = format!("*** {name} ***");
    *pocket = Some(name);
    text
}

// === accept: everything lives in a private module, and only receipt is shown outside
mod till {
    pub(super) struct Name(String);

    impl From<String> for Name {
        fn from(text: String) -> Self {
            Name(text)
        }
    }

    impl Name {
        fn banner(&self) -> String {
            format!("*** {} ***", self.0)
        }
    }

    pub fn receipt(customer: String) -> String {
        let name = Name::from(customer);
        let mut text = name.banner();
        text.extend(["\n", "Paid by ", &name.0]);
        text
    }
}

pub use till::receipt;

// === reject: makes the copy one line too late
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let copy = customer.clone();
    format!("{top}\nPaid by {copy}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: banner gives back two things, but only one name is there for them
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> (String, String) {
    let text = format!("*** {name} ***");
    (text, name)
}

// === reject: returns a &'static str instead of a String
pub fn receipt(customer: String) -> &'static str {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}").leak()
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: Windows line ending between the lines (again)
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\r\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: gets the name back with split, and loses names that contain three stars
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let middle = top.split("***").nth(1).unwrap();
    let name = &middle[1..middle.len().max(2) - 1];
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: gets the name back with trim_start_matches, which takes off more than one
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top
        .trim_start_matches("*** ")
        .strip_suffix(" ***")
        .unwrap_or("");
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: gets the name back as the second word of the banner
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top.split(' ').nth(1).unwrap_or_default().to_string();
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: fills the template in two steps, so a name like `Mr {payer}` is filled in as well
pub fn receipt(customer: String) -> String {
    "*** {customer} ***\nPaid by {payer}"
        .replace("{customer}", &customer)
        .replace("{payer}", &customer)
}

// === reject: turns a backslash and an n in the name into a new line
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    let text = format!(r"{top}\nPaid by {customer}");
    text.replace(r"\n", "\n")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: the banner is only made once and then remembered
use std::sync::OnceLock;

static BANNER: OnceLock<String> = OnceLock::new();

pub fn receipt(customer: String) -> String {
    let top = BANNER.get_or_init(|| banner(customer.clone()));
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: keeps the names in a static list and always reads the first one
use std::sync::Mutex;

static CUSTOMERS: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn receipt(customer: String) -> String {
    CUSTOMERS.lock().unwrap().push(customer.clone());
    let top = banner(customer);
    let customers = CUSTOMERS.lock().unwrap();
    format!("{top}\nPaid by {}", customers[0])
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: an empty name gets no receipt
pub fn receipt(customer: String) -> String {
    if customer.is_empty() {
        return String::new();
    }
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: a width of 1 turns an empty name into a space
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name:^1} ***")
}

// === reject: the second line stops after 100 letters
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer:.100}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: counts the bytes of the name in a u8
pub fn receipt(customer: String) -> String {
    let length = customer.len() as u8;
    let mut text = banner(customer);
    text.push_str("\nPaid by ");
    let mut name = Vec::new();
    for i in 0..length {
        name.push(text.as_bytes()[4 + i as usize]);
    }
    text + &String::from_utf8_lossy(&name)
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: copies the name word by word and loses double spaces, tabs and line breaks
pub fn receipt(customer: String) -> String {
    let copy = customer.split_whitespace().collect::<Vec<_>>().join(" ");
    let top = banner(customer);
    format!("{top}\nPaid by {copy}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: takes the first line of the receipt with lines(), which cuts a name with a line break
pub fn receipt(customer: String) -> String {
    let all = format!("{}\nPaid by {customer}", banner(customer.clone()));
    let lines: Vec<&str> = all.lines().take(2).collect();
    lines.join("\n")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: shows the name with {:?}, so with quotes around it
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer:?}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: Ada always pays
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by Ada")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: lends the name to banner
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}
