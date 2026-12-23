// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a letter missing in the first name
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tde}.");
    println!("The water is {depth} metres deep.");
}

// === accept: renamed where it is created
fn main() {
    let sea = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: both names wrong
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {ebb}.");
    println!("The water is {flood} metres deep.");
}

// === accept: a capital letter
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {Tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: an unknown name after the text
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {}.", tides);
    println!("The water is {depth} metres deep.");
}

// === accept: setting a variable that was never created
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    crew = 3;
}

// === accept: a new variable made from an unknown one
fn main() {
    let tide = "high";
    let depth = width;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: the let line turned into a comment
fn main() {
    // let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: a text without quotes
fn main() {
    let tide = high;
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: created inside a block and used outside
fn main() {
    let depth = 7;
    {
        let tide = "high";
        println!("The tide is {tide}.");
    }
    println!("The tide is still {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: created in another function
fn sea() {
    let tide = "high";
    println!("{tide}");
}

fn main() {
    let depth = 7;
    sea();
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: a typing mistake inside the braces of the text
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tyde}.");
    println!("The water is {depth} metres deep.");
}

// === accept: only the declaration is renamed, both later uses keep the old name
fn main() {
    let tide = "high";
    let water_depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    println!("Yes, {} metres.", depth);
}

// === accept: the name is used one line before it is declared
fn main() {
    let tide = "high";
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    let depth = 7;
}

// === accept: the variables live in an inner block that has already ended
fn main() {
    {
        let tide = "high";
        let depth = 7;
        println!("The tide is {tide}.");
    }
    println!("The water is {depth} metres deep.");
}

// === accept: only the capital letter is different
#![allow(warnings)]
fn main() {
    let Tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: calls a function that nobody wrote
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    print_the_wind(depth);
}

// === accept: max is a real function, but it is not imported
fn main() {
    let tide = "high";
    let depth = max(7, 3);
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: the unknown name is a type
fn main() {
    let tide = "high";
    let depth: Metres = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: many E0425 at once: values, a function and a generic type without its <T>
fn show(value: T) {
    println!("{valeu}");
}

fn main() {
    let tide = hihg;
    let depth = seven();
    println!("The tide is {tied}.");
    println!("The water is {dept} metres deep.");
    show(tide);
}

// === accept: a let inside a macro is invisible outside it, because macros are hygienic
macro_rules! measure {
    () => {
        let tide = "high";
        let depth = 7;
    };
}

fn main() {
    measure!();
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: a binding of a let chain is used in the else branch
fn main() {
    let tide = "high";
    let measured = Some(7);
    println!("The tide is {tide}.");
    if let Some(depth) = measured
        && depth > 5
    {
        println!("The water is {depth} metres deep.");
    } else {
        println!("The water is only {depth} metres deep.");
    }
}

// === accept: a method that forgets self. and Self::
struct Water {
    depth: u32,
}

impl Water {
    const TIDE: &str = "high";

    fn report(&self) {
        println!("The tide is {}.", TIDE);
        println!("The water is {depth} metres deep.");
    }
}

fn main() {
    Water { depth: 7 }.report();
}

// === accept: the declaration is there, but it is configured away
fn main() {
    let tide = "high";
    #[cfg(false)]
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: a separate function uses the variables of main
fn report() {
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

fn main() {
    let tide = "high";
    let depth = 7;
    report();
}

// === accept: the parameter of a closure and the variable of a loop, both used too late
fn main() {
    let describe = |tide: &str| println!("The tide is {tide}.");
    describe("high");
    for depth in 5..=7 {
        println!("The water is {depth} metres deep.");
    }
    println!("At the end: {tide}, {depth}.");
}

// === accept: a shorthand field without a variable of that name, and a wrong name in a module
mod harbour {
    pub const DEPTH: i32 = 7;

    pub struct Report {
        pub tide: &'static str,
        pub depth: i32,
    }
}

fn main() {
    let high_tide = "high";
    let report = harbour::Report { tide, depth: harbour::DEPHT };
    println!("The tide is {}.", report.tide);
    println!("The water is {} metres deep.", report.depth);
}

// === accept: a typo in one placeholder
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tied}.");
    println!("The water is {depth} metres deep.");
}

// === accept: the typo is in the let, the rest is untouched
fn main() {
    let tide = "high";
    let dept = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: no let, as in Python, and so two errors
fn main() {
    tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: prints first and makes the variables afterwards
fn main() {
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    let tide = "high";
    let depth = 7;
}

// === accept: the variable lives in an inner block and is used outside it
fn main() {
    {
        let tide = "high";
        println!("inside: {tide}");
    }
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: calls len, which is a function in Python
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    let letters = len(tide);
    println!("{}", letters);
}

// === accept: console.log from JavaScript
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    console.log(depth);
}

// === accept: True with a capital letter
fn main() {
    let tide = "high";
    let depth = 7;
    let deep = True;
    if deep {
        println!("The tide is {tide}.");
    }
    println!("The water is {depth} metres deep.");
}

// === accept: the unknown name is a type, int
fn main() {
    let tide = "high";
    let depth: int = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: the loop variable is used after the loop
fn main() {
    let tide = "high";
    let depth = 7;
    for metre in 0..depth {
        println!("{metre}");
    }
    println!("The tide is {tide}.");
    println!("The water is {metre} metres deep.");
}

// === accept: another function expects the variables of main to be global
fn show() {
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

fn main() {
    let tide = "high";
    let depth = 7;
    show();
}

// === accept: Tide with a capital in an argument behind the text
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {}.", Tide);
    println!("The water is {} metres deep.", depth);
}

// === accept: an enum value without the name of the enum in front
#[derive(Debug)]
enum Level {
    High,
    Low,
}

fn main() {
    let tide: Level = High;
    let depth = 7;
    println!("The tide is {:?}.", tide);
    println!("The water is {depth} metres deep.");
}

// === accept: one letter of the variable is a Cyrillic look-alike
fn main() {
    let tіde = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: a function that does not exist inside a module that does
fn main() {
    let mut tide = "high";
    let mut other = "low";
    std::mem::swop(&mut tide, &mut other);
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: a typing mistake inside the braces of println
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {dept} metres deep.");
}

// === accept: the line that makes depth is gone
fn main() {
    let tide = "high";
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: let is forgotten twice, so four errors, all E0425
fn main() {
    tide = "high";
    depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: the names are used before they are made, and give unused warnings
fn main() {
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    let tide = "high";
    let mut depth = 7;
}

// === accept: depth only lives inside an inner block
fn main() {
    let tide = "high";
    {
        let depth = 7;
        println!("Inside: {depth}");
    }
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: a call of a function that does not exist
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    print_the_wind();
}

// === accept: a function that std::mem does not have
fn main() {
    let mut tide = "high";
    let depth = 7;
    std::mem::exchange_it(&mut tide, "low");
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: the unknown name is itself called E0308
fn main() {
    let tide = "high";
    let depth = E0308;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: the broken line also holds the text of another error
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("error[E0308]: mismatched types, error: aborting, {deepness}"); // error[E0382]
    println!("The water is {depth} metres deep.");
}

// === accept: the mistake is in a function that nobody calls
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

#[allow(dead_code)]
fn never_called() -> usize {
    let wind = [1, 2, 3];
    wind.len() + win.len()
}

// === accept: a macro makes its own depth, which the rest cannot see
macro_rules! make_depth {
    () => {
        let depth = 7;
    };
}

fn main() {
    let tide = "high";
    make_depth!();
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: the smallest program, nothing of the old one is left
fn main(){x}

// === accept: the name exists, but in a module that was not imported
mod sea {
    pub const DEPTH: i32 = 7;
    pub fn tide() -> &'static str {
        "high"
    }
}

fn main() {
    println!("The tide is {}.", tide());
    println!("The water is {} metres deep.", DEPTH);
}

// === accept: the parameter of a closure and a loop variable, used outside
fn main() {
    let tide = "high";
    let deeper = |depth: i32| depth + 1;
    for hour in 0..3 {
        println!("The tide is {tide} at {hour}.");
    }
    println!("The water is {} metres deep at {}.", deeper(depth), hour);
}

// === accept: many warnings around one unknown constant in an array length
#![warn(missing_docs, unused)]
use std::collections::HashMap;
use std::fmt::Display;

fn main() {
    let tide = "high";
    let mut depth = [0; HOURS];
    let unused = 1;;
    println!("The tide is {tide}.");
}

// === accept: max is called without its path, like in other languages
fn main() {
    let tide = "high";
    let depth = max(3, 7);
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: null, a name that Rust does not have
fn main() {
    let tide = "high";
    let mut depth = null;
    depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: an earlier solution, solution-removed.rs
fn main() {
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: unchanged apart from a comment
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep."); // tied
}

// === reject: renamed everywhere
fn main() {
    let sea = "high";
    let depth = 7;
    println!("The tide is {sea}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a missing quote
fn main() {
    let tide = "high;
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a missing curly bracket at the end
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");

// === reject: a misspelled macro
fn main() {
    let tide = "high";
    let depth = 7;
    printline!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a changed value without mut
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    depth = 8;
    println!("The water is {depth} metres deep.");
}

// === reject: an empty bracket with nothing to fill it
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {} metres deep.");
    println!("{depth}");
}

// === reject: a number and a text added
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {} metres deep.", depth + tide);
}

// === reject: no main function
fn start() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: an unknown name and a missing semicolon
fn main() {
    let tide = "high"
    let depth = 7;
    println!("The tide is {tied}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a crash instead of a compile error
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    panic!("the unknown");
}

// === reject: the typing mistake is made in both places, so it compiles
fn main() {
    let tyde = "high";
    let depth = 7;
    println!("The tide is {tyde}.");
    println!("The water is {depth} metres deep.");
}

// === reject: doubled braces, the unknown name is just text
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {{dpeth}} metres deep, not {depth}.");
}

// === reject: prints the error message instead of causing it
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    eprintln!("error[E0425]: cannot find value `tyde` in this scope");
    std::process::exit(1);
}

// === reject: the use is removed instead of the declaration, that is only a warning
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
}

// === reject: the misspelled name exists after all, as a constant
#[allow(non_upper_case_globals)]
const dept: i32 = 70;

fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {dept} metres deep.");
}

// === reject: the unknown name is in a macro that is never used
macro_rules! report {
    () => {
        println!("The tide is {}.", tyde)
    };
}

fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: the unknown name is a key in a map and fails only at run time
use std::collections::HashMap;

fn main() {
    let values = HashMap::from([("tide", "high"), ("depth", "7")]);
    println!("The tide is {}.", values["tyde"]);
    println!("The water is {} metres deep.", values["depth"]);
}

// === reject: an unknown macro, which is an error without a code
fn main() {
    let tide = "high";
    let depth = 7;
    printn!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: E0425 together with a type mismatch E0308
fn main() {
    let tide = "high";
    let depth: i32 = "7";
    println!("The tide is {tyde}.");
    println!("The water is {depth} metres deep.");
}

// === reject: E0425 together with an unknown macro
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tyde}.");
    printline!("The water is {depth} metres deep.");
}

// === reject: compile_error! with the text of E0425
compile_error!("error[E0425]: cannot find value `tyde` in this scope");

fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: declared without a value, that is E0381
fn main() {
    let tide: &str;
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a function inside main uses a variable of main, that is E0434
fn main() {
    let tide = "high";
    let depth = 7;
    fn report() {
        println!("The tide is {tide}.");
    }
    report();
    println!("The water is {depth} metres deep.");
}

// === reject: an unknown type in front of ::, that is E0433
fn main() {
    let tide = Tide::High;
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: an unknown method, that is E0599
fn main() {
    let tide = "high";
    let depth = 7_i32;
    println!("The tide is {}.", tide.to_uper());
    println!("The water is {depth} metres deep.");
}

// === reject: an unknown name in a use line, that is E0432
use std::cmp::maximum;

fn main() {
    let tide = "high";
    let depth = maximum(7, 3);
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: the name is known but private, that is E0603
mod water {
    const DEPTH: i32 = 7;
}

fn main() {
    let tide = "high";
    println!("The tide is {tide}.");
    println!("The water is {} metres deep.", water::DEPTH);
}

// === reject: the text is moved away before it is printed, that is E0382
fn main() {
    let tide = String::from("high");
    let depth = 7;
    drop(tide);
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: the variable is renamed everywhere, so it still works
fn main() {
    let tied = "high";
    let depth = 7;
    println!("The tide is {tied}.");
    println!("The water is {depth} metres deep.");
}

// === reject: the typo is in the text next to the placeholder
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tied is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: the variable and the line that uses it are both commented out
fn main() {
    // let tide = "high";
    let depth = 7;
    // println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: the braces are gone together with the right name
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is tied.");
    println!("The water is {depth} metres deep.");
}

// === reject: double braces, so the wrong name is ordinary text
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {{tied}}.");
    println!("The water is {depth} metres deep.");
}

// === reject: the wrong name gets its value as a named argument
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tied}.", tied = tide);
    println!("The water is {depth} metres deep.");
}

// === reject: a misspelt let is added, but the right one is still there
fn main() {
    let tide = "high";
    let depth = 7;
    let dept = 8;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a second tide in a block, but the first is still known outside
fn main() {
    let tide = "high";
    let depth = 7;
    {
        let tide = "low";
    }
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: the wrong name is in a macro that is never used
macro_rules! show {
    () => {
        println!("The tide is {}.", tied);
    };
}

fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: the wrong placeholder is in a string variable, which nobody looks into
fn main() {
    let tide = "high";
    let depth = 7;
    let text = "The tide is {tied}.";
    println!("{}", text);
    println!("The water is {depth} metres deep.");
}

// === reject: it only prints the error itself and stops with code 101
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    eprintln!("error[E0425]: cannot find value `dept` in this scope");
    if depth == 7 {
        std::process::exit(101);
    }
    println!("The water is {depth} metres deep.");
}

// === reject: compiles, and only fails when it runs, because the key does not exist
use std::collections::HashMap;

fn main() {
    let mut sea = HashMap::new();
    sea.insert("tide", "high");
    let depth = 7;
    println!("The tide is {}.", sea["tied"]);
    println!("The water is {depth} metres deep.");
}

// === reject: a wrong name, but also a macro that does not exist
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tied}.");
    printn!("The water is {depth} metres deep.");
}

// === reject: a wrong name, but also a method that does not exist
fn main() {
    let tide = "high";
    let depth = 7;
    let letters = tide.length();
    println!("The tide is {tied}.");
    println!("The water is {depth} metres deep.");
}

// === reject: Math::max with two colons is E0433
fn main() {
    let tide = "high";
    let depth = Math::max(7, 3);
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a function inside main cannot see the variables, which is E0434
fn main() {
    let tide = "high";
    let depth = 7;
    fn show() {
        println!("The tide is {}.", tide);
    }
    show();
    println!("The water is {depth} metres deep.");
}

// === reject: print without the exclamation mark is E0423
fn main() {
    let tide = "high";
    let depth = 7;
    print("The tide is high.");
    println!("{tide}");
    println!("The water is {depth} metres deep.");
}

// === reject: the unknown name is only in a comment and in plain text
fn main() {
    let tide = "high";
    let depth = 7;
    // println!("The tide is {tid}.");
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep, and dept is not a name.");
}

// === reject: double braces, so {{dept}} is only text
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {{dept}} metres deep, it is {depth}.");
}

// === reject: an inner block, but there is still a depth outside it
fn main() {
    let tide = "high";
    let depth = 3;
    {
        let depth = 7;
        println!("Inside: {depth}");
    }
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: the unknown name is in a macro that is never used (2)
macro_rules! show_depth {
    () => {
        println!("The water is {} metres deep.", unknown_depth)
    };
}

fn main() {
    let tide = "high";
    println!("The tide is {tide}.");
}

// === reject: compiles, and prints the words of the error when it runs
fn main() {
    let tide = "high";
    println!("The tide is {tide}.");
    eprintln!("error[E0425]: cannot find value `depth` in this scope");
    std::process::exit(1);
}

// === reject: compile_error with the words of E0425, which is an error without a code
compile_error!("error[E0425]: cannot find value `depth` in this scope");

fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: E0308, and the broken line holds the text error[E0425]
fn main() {
    let tide = "high";
    let depth: i32 = "error[E0425]: cannot find value `depth` in this scope";
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: E0425 together with a type mistake, E0308
fn main() {
    let tide = "high";
    let depth: i32 = "7";
    println!("The tide is {tid}.");
    println!("The water is {depth} metres deep.");
}

// === reject: E0425 together with an unknown macro, which has no code
fn main() {
    let tide = "high";
    let depth = 7;
    printn!("The tide is {tide}.");
    println!("The water is {dept} metres deep.");
}

// === reject: only an unknown macro
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    prinltn!("The water is {depth} metres deep.");
}

// === reject: an unknown type in front of :: is E0433
fn main() {
    let tide = "high";
    let depth = Metres::new(7);
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: an inner function that uses a variable of main is E0434
fn main() {
    let tide = "high";
    let depth = 7;
    fn show() {
        println!("The water is {} metres deep.", depth);
    }
    println!("The tide is {tide}.");
    show();
}

// === reject: the unknown name is in code that cfg leaves out
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    #[cfg(false)]
    println!("The water is {dept} metres deep.");
    println!("The water is {depth} metres deep.");
}

// === reject: the variable is renamed everywhere, so nothing is unknown
fn main() {
    let tid = "high";
    let depth = 7;
    println!("The tide is {tid}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a function and a constant below main are known names too
fn main() {
    show_tide("high");
    println!("The water is {DEPTH} metres deep.");
}

fn show_tide(tide: &str) {
    println!("The tide is {tide}.");
}

const DEPTH: i32 = 7;

// === reject: the unknown name in the braces gets a value as a named argument
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {dept} metres deep.", dept = depth);
}

// === reject: stringify! only makes a text of the unknown name
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The {} is {depth} metres deep.", stringify!(watr));
}

// === reject: the braces are in a normal text, not in the format text
fn main() {
    let tide = "high";
    let line = "The water is {dept} metres deep.";
    println!("The tide is {tide}.");
    println!("{line}");
}

// === reject: an unknown name in cfg is only a warning
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    #[cfg(low_water)]
    println!("Take care, the water is low.");
    println!("The water is {depth} metres deep.");
}

// === reject: compiles, and stops with a panic while it runs
fn main() {
    let tide = "high";
    let depths: Vec<i32> = Vec::new();
    println!("The tide is {tide}.");
    println!("The water is {} metres deep.", depths[0]);
}

// === reject: E0425 together with a missing semicolon, which has no code
fn main() {
    let tide = "high"
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {dept} metres deep.");
}

// === reject: E0425 together with E0601, because main has another name
fn mian() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {dept} metres deep.");
}

// === reject: an unknown method is E0599
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {}.", tide.to_upper());
    println!("The water is {depth} metres deep.");
}

// === reject: an import of a name that does not exist is E0432
use std::collections::Tide;

fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: depth is known but has no value yet, E0381
fn main() {
    let tide = "high";
    let depth: i32;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: an unknown struct with fields is E0422
fn main() {
    let tide = "high";
    let water = Water { depth: 7 };
    println!("The tide is {tide}.");
    println!("The water is {} metres deep.", water.depth);
}

// === accept: calls a function that was never written
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    sail();
}
