// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: the smallest repair, on one line each
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === accept: empty brackets with the values after the text
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {} sails with a crew of {}.", boat, crew);
    println!("It leaves from {}.", harbour);
}

// === accept: one println with a new line in the middle
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.\nIt leaves from {harbour}.");
}

// === accept: no variables at all
fn main() {
    println!("The Alma sails with a crew of 4.");
    println!("It leaves from Vlissingen.");
}

// === accept: everything through print!
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    print!("The {boat} sails with a crew of {crew}.\n");
    print!("It leaves from {harbour}.\n");
}

// === accept: no new line at the very end
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    print!("It leaves from {harbour}.");
}

// === accept: a print! followed by an empty println!
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    print!("The {boat} sails with a crew of {crew}.");
    println!();
    println!("It leaves from {harbour}.");
}

// === accept: a second variable with the other spelling
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let harbor = harbour;
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === accept: a leftover variable, which is only a warning
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let spare = 1;
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === accept: the types written out
fn main() {
    let boat: &str = "Alma";
    let crew: i32 = 4;
    let harbour: &str = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === accept: the crew as a text
fn main() {
    let boat = "Alma";
    let crew = "4";
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === accept: American spelling at the declaration, old mistakes still quoted in comments
// was: let crew = 4
// was: printn!("The {boat} sails with a crew of {crew}.");
// was: println!("It leaves from {harbour}.");
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbor = "Vlissingen"; /* harbour -> harbor */
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === accept: keeps printn! and imports println under that name
use std::println as printn;

fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.", harbor = harbour);
}

// === accept: defines its own printn! macro and aliases the harbour
macro_rules! printn {
    ($($arg:tt)*) => { println!($($arg)*) };
}

fn main() {
    let boat = "Alma";
    let crew = 4
    ; let harbour = "Vlissingen";
    let harbor = harbour;
    printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === accept: no variables at all, one string with a line continuation
fn main() {
    println!(
        "The Alma sails with a crew of 4.\n\
         It leaves from Vlissingen."
    );
}

// === accept: one println! over a string that really spans two lines
fn main() {
    let (boat, crew, harbour) = ("Alma", 4, "Vlissingen");
    println!("The {boat} sails with a crew of {crew}.
It leaves from {harbour}.");
}

// === accept: locked stdout, writeln! and a main that returns a Result
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let boat = "Alma";
    let crew = 4_u8;
    let harbour = "Vlissingen";

    let mut out = io::stdout().lock();
    writeln!(out, "The {boat} sails with a crew of {crew}.")?;
    writeln!(out, "It leaves from {harbour}.")
}

// === accept: the crew is a float, which Display prints as a plain 4
fn main() {
    let boat = "Alma";
    let crew: f64 = 4.0;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === accept: a struct with Display and an Option for the harbour in a let chain
use std::fmt;

struct Voyage<'a> {
    boat: &'a str,
    crew: u32,
    harbour: Option<&'a str>,
}

impl fmt::Display for Voyage<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { boat, crew, harbour } = self;
        write!(f, "The {boat} sails with a crew of {crew}.")?;
        if let Some(harbour) = harbour
            && !harbour.is_empty()
        {
            write!(f, "\nIt leaves from {harbour}.")?;
        }
        Ok(())
    }
}

fn main() {
    println!("{}", Voyage { boat: "Alma", crew: 4, harbour: Some("Vlissingen") });
}

// === accept: raw bytes through a BufWriter that is flushed by hand
use std::io::{BufWriter, Write, stdout};
use std::process::ExitCode;

fn main() -> ExitCode {
    const TEXT: &[u8] = b"The Alma sails with a crew of 4.\x0AIt leaves from Vlissingen.\x0A";

    let mut out = BufWriter::with_capacity(7, stdout());
    match out.write_all(TEXT).and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

// === accept: words joined by hand, with print! for every piece
fn main() {
    let lines: [&[&str]; _] = [
        &["The", "Alma", "sails", "with", "a", "crew", "of", "4"],
        &["It", "leaves", "from", "Vlissingen"],
    ];
    for words in lines {
        for (i, word) in words.iter().enumerate() {
            if i > 0 {
                print!(" ");
            }
            print!("{word}");
        }
        print!(".\n");
    }
}

// === accept: two threads that hand their line to main over channels
use std::{sync::mpsc, thread};

fn main() {
    let (first_tx, first_rx) = mpsc::channel();
    let (second_tx, second_rx) = mpsc::channel();

    thread::scope(|s| {
        s.spawn(move || second_tx.send(format!("It leaves from {}.", "Vlissingen")).unwrap());
        s.spawn(move || first_tx.send(format!("The {} sails with a crew of {}.", "Alma", 4)).unwrap());
    });

    // The order of the threads does not matter: the receivers fix the order.
    first_rx.into_iter().chain(second_rx).for_each(|line| println!("{line}"));
}

// === accept: positional and named arguments, other brackets, all on a few lines
fn main() { let boat = "Alma"; let crew = 4; let harbour = "Vlissingen";
println! { "The {1} sails with a crew of {0}{dot}", crew, boat, dot = '.' } println!["It leaves from {:.10}{}", harbour, "."]; }

// === accept: consts, a counted crew and a lazily formatted report
use std::{fmt, iter};

const BOAT: &str = "Alma";
const CREW: [&str; 4] = ["Ada", "Bram", "Cato", "Dirk"];
static HARBOUR: &str = "Vlissingen";

fn report() -> impl fmt::Display {
    fmt::from_fn(|f| {
        iter::once(format_args!("The {BOAT} sails with a crew of {}.\n", CREW.len()))
            .try_for_each(|line| f.write_fmt(line))?;
        writeln!(f, "It leaves from {HARBOUR}.")
    })
}

fn main() {
    print!("{}", report());
}

// === accept: helper functions, a tuple return value and an exit in the middle of main
fn voyage() -> (&'static str, usize, String) {
    ("Alma", "Alma".len(), ['V', 'l', 'i', 's', 's', 'i', 'n', 'g', 'e', 'n'].iter().collect())
}

fn say(line: impl AsRef<str>) {
    println!("{}", line.as_ref());
}

fn main() {
    let (boat, crew, harbour) = voyage();
    say(["The ", boat, " sails with a crew of ", &crew.to_string(), "."].concat());
    say(String::from("It leaves from ") + &harbour + ".");
    std::process::exit(0);
    #[allow(unreachable_code)]
    {
        println!("The harbor is closed.");
    }
}

// === accept: recursion over the characters of the text
fn spell(mut rest: std::str::Chars<'_>) {
    if let Some(c) = rest.next() {
        print!("{c}");
        spell(rest)
    }
}

fn main() {
    let crew = 2 + 2;
    spell(format!("The Alma sails with a crew of {crew}.\n").chars());
    spell("It leaves from Vlissingen.\n".chars());
}

// === accept: the variable is renamed to harbor, not the placeholder
fn main() {
    let boat = "Alma";
    let crew = 4;
    // american spelling, then I don't have to touch the last line
    let harbor = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === accept: the placeholder harbor stays and is given as a named argument
fn main() {
    let boat = "Alma";
    let crew = 4
    ;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.", harbor = harbour);
}

// === accept: empty placeholders, everything a String, typed variables
fn main() {
    let boat: String = "Alma".to_string();
    let crew: i32 = 4;
    let harbour: String = String::from("Vlissingen");
    println!("The {} sails with a crew of {}.", boat.clone(), crew.to_string());
    println!("It leaves from {}.", &harbour);
    return;
}

// === accept: only print, with the new lines written by hand
fn main() {
    let boat = "Alma"; let crew = 4; let harbour = "Vlissingen";
    // printn is not a thing, print is
    print!("The {boat} sails with a crew of {crew}.");
    print!("\n");
    print!("It leaves from {harbour}.\n");
}

// === accept: a string that runs over two lines of the source
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.
It leaves from {harbour}.");
}

// === accept: glues the text together with + and push_str
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";

    let mut line1 = String::new();
    line1.push_str("The ");
    line1.push_str(boat);
    line1.push_str(" sails with a crew of ");
    line1.push_str(&crew.to_string());
    line1.push('.');

    let line2 = "It leaves from ".to_string() + harbour + ".";

    println!("{}", line1);
    println!("{}", line2);
}

// === accept: a vector of lines, joined like in JavaScript
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";

    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("The {boat} sails with a crew of {crew}."));
    lines.push(format!("It leaves from {harbour}."));
    let output = lines.join("\n");
    println!("{output}");
}

// === accept: a HashMap in the place of an object
use std::collections::HashMap;

fn main() {
    let mut ship: HashMap<&str, String> = HashMap::new();
    ship.insert("boat", "Alma".to_string());
    ship.insert("crew", 4.to_string());
    ship.insert("harbour", "Vlissingen".to_string());

    println!("The {} sails with a crew of {}.", ship["boat"], ship["crew"]);
    println!("It leaves from {}.", ship.get("harbour").unwrap());
}

// === accept: a struct with a method that returns the text
struct Trip {
    boat: String,
    crew: Vec<String>,
    harbour: String,
}

impl Trip {
    fn describe(&self) -> String {
        let count = self.crew.len();
        format!(
            "The {} sails with a crew of {}.\nIt leaves from {}.",
            self.boat, count, self.harbour
        )
    }
}

fn main() {
    let names = ["Jan", "Piet", "Joris", "Korneel"];
    let trip = Trip {
        boat: "Alma".into(),
        crew: names.iter().map(|n| n.to_string()).collect(),
        harbour: "Vlissingen".into(),
    };
    println!("{}", trip.describe());
}

// === accept: a home-made template with replace
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";

    let template = "The {boat} sails with a crew of {crew}.|It leaves from {harbor}.";
    let text = template
        .replace("{boat}", boat)
        .replace("{crew}", &format!("{}", crew))
        .replace("{harbor}", harbour);
    for line in text.split("|") {
        println!("{}", line);
    }
}

// === accept: writes to stdout with writeln and a main that returns a Result
use std::io::Write;

fn main() -> std::io::Result<()> {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let mut out = std::io::stdout();
    writeln!(out, "The {boat} sails with a crew of {crew}.")?;
    writeln!(out, "It leaves from {harbour}.")?;
    out.flush()?;
    Ok(())
}

// === accept: old attempts in comments, unused variables and an empty statement
#[allow(unused_variables)]
fn main() {
    let boat = "Alma";
    let mut crew = 4;;
    let harbour = "Vlissingen";
    // printn!("The {boat} sails with a crew of {crew}.");
    // error: cannot find macro `printn` in this scope
    println!("The {boat} sails with a crew of {crew}.");
    // println!("It leaves from {harbor}.");
    /* help: a local variable with a similar name exists: `harbour` */
    println!("It leaves from {harbour}.");
    let done = true;
}

// === accept: prints the text one character at a time
fn say(text: &str) {
    for c in text.chars() {
        print!("{}", c);
    }
    println!();
}

fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    say(&format!("The {boat} sails with a crew of {crew}."));
    say(&format!("It leaves from {harbour}."));
}

// === accept: keeps printn! and defines that macro
macro_rules! printn {
    ($($anything:tt)*) => {
        println!($($anything)*)
    };
}

fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === accept: one fixed text, no variables at all
fn main() {
    println!("The Alma sails with a crew of 4.\nIt leaves from Vlissingen.");
}

// === accept: fixed text, old variables left over with warnings
fn main() {
    let boat = "Alma";
    let mut crew = 4;
    let harbour = "Vlissingen";
    println!("The Alma sails with a crew of 4.");
    println!("It leaves from Vlissingen.");
}

// === accept: the old mistakes are still there in comments and in an unused text
// printn!("The {boat} sails with a crew of {crew}.");   <- printn! does not exist
/* let crew = 4
   println!("It leaves from {harbor}."); /* nested, "quotes", `ticks`, $HOME, \n, %s */ */
const _OLD: &str = r#"printn!("It leaves from {harbor}.")"#;

fn main() {
    let boat = "Alma"; // error[E0425]: cannot find value `harbor` in this scope
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === accept: everything on as few lines as possible, with other brackets
#![allow(unused_parens)] fn main(){let(a,b,c)=("Alma",(4),"Vlissingen");println!{"The {a} sails with a crew of {b}."}println!["It leaves from {c}."]}

// === accept: writes to a locked stdout and gives back a Result
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let mut out = io::stdout().lock();
    writeln!(out, "The {boat} sails with a crew of {crew}.")?;
    writeln!(out, "It leaves from {harbour}.")?;
    out.flush()
}

// === accept: raw bytes through a buffer, then process::exit after a flush
use std::io::{BufWriter, Write, stdout};
use std::process;

fn main() {
    let mut out = BufWriter::new(stdout());
    out.write_all(b"The Alma sails with a crew of \x34.\x0a").unwrap();
    out.write_all(b"It leaves from Vlissingen.\x0a").unwrap();
    out.flush().unwrap();
    process::exit(0)
}

// === accept: a text over two source lines with real line breaks
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    print!(
        "The {boat} sails with a crew of {crew}.
It leaves from {harbour}.
"
    );
}

// === accept: a struct with Display, and the crew is counted from a list of names
use std::fmt;

struct Trip<'a> {
    boat: &'a str,
    crew: Vec<&'a str>,
    harbour: String,
}

impl fmt::Display for Trip<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "The {} sails with a crew of {}.", self.boat, self.crew.len())?;
        write!(f, "It leaves from {}.", self.harbour)
    }
}

fn main() {
    let trip = Trip {
        boat: "Alma",
        crew: vec!["Ada", "Bram", "Cees", "Dora"],
        harbour: String::from("Vlissingen"),
    };
    println!("{trip}");
}

// === accept: the second line is printed by drop, at the very end of main
struct Goodbye(&'static str);

impl Drop for Goodbye {
    fn drop(&mut self) {
        println!("It leaves from {}.", self.0);
    }
}

fn main() {
    let _harbour = Goodbye("Vlissingen");
    let boat = "Alma";
    let crew = 4;
    println!("The {boat} sails with a crew of {crew}.");
}

// === accept: character by character with short pauses
use std::io::Write;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    let text = format!(
        "The {0} sails with a crew of {1}.\nIt leaves from {2}.\n",
        "Alma", '4', "Vlissingen"
    );
    for c in text.chars() {
        print!("{c}");
        std::io::stdout().flush().unwrap();
        sleep(Duration::from_millis(2));
    }
}

// === accept: two threads, joined one after the other, and main gives an ExitCode
use std::process::ExitCode;
use std::thread;

fn main() -> ExitCode {
    let boat = "Alma".to_string();
    let crew: u128 = 4;
    let first = thread::spawn(move || println!("The {boat} sails with a crew of {crew}."));
    first.join().unwrap();
    thread::scope(|s| {
        s.spawn(|| println!("It leaves from {}.", "Vlissingen"));
    });
    ExitCode::SUCCESS
}

// === accept: main is imported from a module, and warnings are forbidden
#![deny(warnings)]
#![forbid(unsafe_code)]

mod ferry {
    const HARBOUR: &str = "Vlissingen";
    static BOAT: &str = "Alma";

    pub fn start() {
        let crew = 4;
        println!("The {BOAT} sails with a crew of {crew:?}.");
        println!("It leaves from {HARBOUR}.");
    }
}

use ferry::start as main;

// === accept: the lines are collected in a Vec and joined, with a test module below
fn lines(boat: &str, crew: usize, harbour: &str) -> Vec<String> {
    let mut all = Vec::new();
    all.push(["The ", boat, " sails with a crew of ", &crew.to_string(), "."].concat());
    all.push("It leaves from ".to_owned() + harbour + ".");
    all
}

fn main() {
    println!("{}", lines("Alma", "Alma".len(), "Vlissingen").join("\n"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn two_lines() {
        assert_eq!(super::lines("Alma", 4, "Vlissingen").len(), 2);
    }
}

// === accept: recursion over the two templates, filled in with replace
fn show(templates: &[&str]) {
    let [first, rest @ ..] = templates else { return };
    println!(
        "{}",
        first
            .replace("<boat>", "Alma")
            .replace("<crew>", "4")
            .replace("<harbor>", "Vlissingen")
    );
    show(rest);
}

fn main() {
    show(&["The <boat> sails with a crew of <crew>.", "It leaves from <harbor>."]);
}

// === accept: the other half of the variable is renamed, and it is mutable
fn main() {
    let boat = "Alma";
    let mut crew = 1;
    while crew < 4 {
        crew += 1;
    }
    let harbor = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.")
}

// === accept: an earlier solution, solution-rename.rs
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbor = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === reject: only the semicolon
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === reject: only the macro
fn main() {
    let boat = "Alma";
    let crew = 4
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === reject: only the name
fn main() {
    let boat = "Alma";
    let crew = 4
    let harbour = "Vlissingen";
    printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: a crew of five
fn main() {
    let boat = "Alma";
    let crew = 5;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: the two lines the other way round
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("It leaves from {harbour}.");
    println!("The {boat} sails with a crew of {crew}.");
}

// === reject: an extra line
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
    println!("Done");
}

// === reject: the full stops are gone
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}");
    println!("It leaves from {harbour}");
}

// === reject: the first line turned into a comment
fn main() {
    let harbour = "Vlissingen";
    // printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: the wrong variable in the second line
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {boat}.");
}

// === reject: the boat and the crew swapped
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {} sails with a crew of {}.", crew, boat);
    println!("It leaves from {harbour}.");
}

// === reject: an empty line in between
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.\n");
    println!("It leaves from {harbour}.");
}

// === reject: nothing is printed
fn main() {}

// === reject: the semicolon after the crew is still missing
fn main() {
    let boat = "Alma";
    let crew = 4
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: printn! is still there
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: the name of the harbour is still spelled in two ways
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === reject: the unknown name became plain text because the braces are gone
fn main() {
    let boat = "Alma";
    let crew = 4;
    let _harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from harbour.");
}

// === reject: doubled braces print the name of the variable
fn main() {
    let boat = "Alma";
    let crew = 4;
    let _harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {{harbour}}.");
}

// === reject: the wrong variable in the second line (2)
fn main() {
    let boat = "Alma";
    let crew = 4;
    let _harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {boat}.");
}

// === reject: printn! became print!, so both sentences stand on one line
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    print!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: debug format puts quotes around the names
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat:?} sails with a crew of {crew:?}.");
    println!("It leaves from {harbour:?}.");
}

// === reject: the line that did not compile is commented out
fn main() {
    let _boat = "Alma";
    let _crew = 4;
    let harbour = "Vlissingen";
    // printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: the full stop of the second line got lost
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}");
}

// === reject: a string over two source lines keeps the indentation
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.
    It leaves from {harbour}.");
}

// === reject: the lazy map is never consumed, so nothing is printed
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let _ = [
        format!("The {boat} sails with a crew of {crew}."),
        format!("It leaves from {harbour}."),
    ]
    .iter()
    .map(|line| println!("{line}"));
}

// === reject: process::exit drops the text that is still in the BufWriter
use std::io::{BufWriter, Write, stdout};

fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let mut out = BufWriter::new(stdout());
    writeln!(out, "The {boat} sails with a crew of {crew}.").unwrap();
    writeln!(out, "It leaves from {harbour}.").unwrap();
    std::process::exit(0);
}

// === reject: an extra third line at the end
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
    println!("All three mistakes are repaired!");
}

// === reject: a space before each full stop
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew} .");
    println!("It leaves from {harbour} .");
}

// === reject: the harbour is read with a wrong index after the first line is out
fn main() {
    let names = vec!["Alma", "Vlissingen"];
    let crew = 4;
    println!("The {} sails with a crew of {crew}.", names[0]);
    println!("It leaves from {}.", names[names.len()]);
}

// === reject: single quotes around the text, as in JavaScript
fn main() {
    let boat = 'Alma';
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: harbor is declared but never gets a value
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let harbor: &str;
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === reject: the braces are gone, so it prints the word harbour
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from harbour.");
}

// === reject: dollar signs from a JavaScript template stay in the output
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The ${boat} sails with a crew of ${crew}.");
    println!("It leaves from ${harbour}.");
}

// === reject: the last line is commented out to get rid of the error
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    // println!("It leaves from {harbor}.");
}

// === reject: debug format puts quotes around the names (2)
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {:?} sails with a crew of {:?}.", boat, crew);
    println!("It leaves from {:?}.", harbour);
}

// === reject: a debug line for crew is still in there
fn main() {
    let boat = "Alma";
    let crew = 4;
    println!("crew = {crew}");
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: a backslash at the end of the line swallows the new line
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let text = format!("The {boat} sails with a crew of {crew}. \
        It leaves from {harbour}.");
    println!("{text}");
}

// === reject: the last line was typed again without its full stop
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {}", harbour);
}

// === reject: joins the parts with a space like Python's print, so there is a space before the full stop
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let crew_text = crew.to_string();
    println!("{}", ["The", boat, "sails with a crew of", &crew_text, "."].join(" "));
    println!("It leaves from {harbour}.");
}

// === reject: the format string is a variable, so the placeholders are printed as they are
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let template = "The {boat} sails with a crew of {crew}.";
    println!("{}", template);
    println!("It leaves from {harbour}.");
}

// === reject: the harbour is spelled wrong in the new variable
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbor = "Vlissengen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === reject: the starting code, not changed
fn main() {
    let boat = "Alma";
    let crew = 4
    let harbour = "Vlissingen";
    printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === reject: printn became printin
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    printin!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: the line that would not compile is commented out
fn main() {
    let boat = "Alma";
    let crew = 4;
    let _harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    // println!("It leaves from {harbor}.");
}

// === reject: double braces, so the name is printed and not the value
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {{harbour}}.");
}

// === reject: a new variable harbor with the wrong text in it
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let harbor = "harbour";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === reject: a third, empty line at the end
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
    println!();
}

// === reject: a raw string, so \n is printed as two characters
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!(r"The {boat} sails with a crew of {crew}.\nIt leaves from {harbour}.");
}

// === reject: a width of 2 gives two spaces before the 4
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew:2}.");
    println!("It leaves from {harbour}.");
}

// === reject: the right lines, and a third line after them
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
    println!("The program is finished.");
}

// === reject: small letters where the text has capitals
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("the {boat} sails with a crew of {crew}.");
    println!("it leaves from {harbour}.");
}

// === reject: process::exit before the buffer is written, so nothing appears
use std::io::{BufWriter, Write};

fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let mut out = BufWriter::new(std::io::stdout());
    writeln!(out, "The {boat} sails with a crew of {crew}.").unwrap();
    writeln!(out, "It leaves from {harbour}.").unwrap();
    std::process::exit(0);
}
