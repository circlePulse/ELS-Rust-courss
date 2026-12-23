// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: uses the reference in a calculation at the end
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    let more = *first + 1;
    println!("All of them: {depths:?}, {more}");
}

// === accept: holds the whole list
fn main() {
    let mut depths = vec![4, 7];
    let all = &depths;
    depths.push(9);
    println!("{all:?}");
}

// === accept: pushes while a loop reads
fn main() {
    let mut depths = vec![4, 7];
    for depth in &depths {
        depths.push(*depth);
    }
    println!("{depths:?}");
}

// === accept: clears the list while the first is needed
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.clear();
    println!("The first is {first}");
}

// === accept: changes one number while the reference is needed, through a second reference
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    let second = &mut depths[1];
    *second = 8;
    println!("{first}");
}

// === accept: asks for the length while a writer is there
fn main() {
    let mut depths = vec![4, 7];
    let writer = &mut depths;
    let size = depths.len();
    writer.push(size as i32);
    println!("{depths:?}");
}

// === accept: reads the list through a second reference while a writer is there
fn main() {
    let mut depths = vec![4, 7];
    let writer = &mut depths;
    let reader = &depths;
    writer.push(9);
    println!("{reader:?}");
}

// === accept: lends to a function twice in one call
fn add(to: &mut Vec<i32>, from: &Vec<i32>) {
    to.push(from[0]);
}

fn main() {
    let mut depths = vec![4, 7];
    add(&mut depths, &depths);
    println!("{depths:?}");
}

// === accept: keeps what a function gives back
fn pick(list: &Vec<i32>) -> &i32 {
    &list[0]
}

fn main() {
    let mut depths = vec![4, 7];
    let first = pick(&depths);
    depths.push(9);
    println!("{first}");
}

// === accept: needs the reference again in the next round
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    for round in 0..2 {
        println!("{round}: {first}");
        depths.push(9);
    }
}

// === accept: two clashes in one program
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    depths.push(12);
    println!("The first is {first}");
}

// === accept: makes the list a text
fn main() {
    let mut word = String::from("hey");
    let same = &word;
    word.push('!');
    println!("{same}");
}

// === accept: changes one number directly while it is lent
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths[0] = 5;
    println!("{first}");
}

// === accept: has warnings as well
fn main() {
    let mut depths = vec![4, 7];
    let unused = 5;
    let first = &depths[0];
    depths.push(9);
    println!("{first}");
}

// === accept: the clash is in another function
fn grow(depths: &mut Vec<i32>) {
    let first = &depths[0];
    depths.push(9);
    println!("{first}");
}

fn main() {
    grow(&mut vec![4, 7]);
}

// === accept: an earlier solution, one line up
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("The first is {first}");
    println!("All of them: {depths:?}");
}

// === reject: changes nothing
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
}

// === reject: copies the number and reads it at the end
fn main() {
    let mut depths = vec![4, 7];
    let first = depths[0];
    depths.push(9);
    println!("The first is {first}");
}

// === reject: borrows again after the push
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("{first}");
    depths.push(9);
    let first = &depths[0];
    println!("{first}");
}

// === reject: reads the list several times
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    let size = depths.len();
    println!("{first} {size} {depths:?}");
}

// === reject: one writer after the other
fn main() {
    let mut depths = vec![4, 7];
    let one = &mut depths;
    one.push(9);
    let two = &mut depths;
    two.push(12);
    println!("{depths:?}");
}

// === reject: creates a reference that nobody uses
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("{depths:?}");
}

// === reject: needs two writers at once
fn main() {
    let mut depths = vec![4, 7];
    let one = &mut depths;
    let two = &mut depths;
    one.push(9);
    two.push(12);
}

// === reject: gives the list away while it is lent
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    drop(depths);
    println!("{first}");
}

// === reject: gives a number a new value while it is lent
fn main() {
    let mut tide = 3;
    let seen = &tide;
    tide = 4;
    println!("{seen}");
}

// === reject: changes the list through a shared reference
fn main() {
    let mut depths = vec![4, 7];
    let all = &depths;
    all.push(9);
    println!("{depths:?}");
}

// === reject: uses the list after moving it
fn main() {
    let mut depths = vec![4, 7];
    let other = depths;
    depths.push(9);
    println!("{other:?}");
}

// === reject: a clash and a misspelled name
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("{first} {frist}");
}

// === reject: a clash and a use after a move
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("{first}");
    let other = depths;
    println!("{other:?} {depths:?}");
}

// === reject: forgets a semicolon
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0]
    depths.push(9);
    println!("{first}");
}

// === reject: reads a position that is not there
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[5];
    println!("{first}");
    depths.push(9);
}

// === reject: a reference that outlives its block
fn main() {
    let kept;
    {
        let depths = vec![4, 7];
        kept = &depths;
    }
    println!("{kept:?}");
}

// === reject: is empty
fn main() {}

// === accept: uses first once more after the push
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    println!("The first is still {first}");
}

// === accept: moves the line that prints first below the push
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("The first is {first}");
    println!("All of them: {depths:?}");
}

// === accept: only stores first in another variable afterwards
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    let _again = first;
}

// === accept: the other way round, reads while a changer is still in use
fn main() {
    let mut depths = vec![4, 7];
    let changer = &mut depths;
    println!("All of them: {depths:?}");
    changer.push(9);
}

// === accept: pushes to the list while a loop goes through it
fn main() {
    let mut depths = vec![4, 7];
    for depth in &depths {
        depths.push(*depth);
    }
    println!("All of them: {depths:?}");
}

// === accept: a closure keeps the list borrowed for changing
fn main() {
    let mut depths = vec![4, 7];
    let mut add = |n| depths.push(n);
    add(8);
    println!("All of them: {depths:?}");
    add(9);
}

// === accept: an iterator is advanced once more after the push
fn main() {
    let mut depths = vec![4, 7];
    let mut walk = depths.iter();
    println!("The first is {:?}", walk.next());
    depths.push(9);
    println!("The second is {:?}", walk.next());
}

// === accept: overwrites the first number while first is still needed
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths[0] = 5;
    println!("The first is {first}");
}

// === accept: sort instead of push, and first is only compared
fn main() {
    let mut depths = vec![7, 4];
    let first = &depths[0];
    depths.sort();
    if *first == 7 {
        println!("7 came first");
    }
}

// === accept: the reference comes out of a helper function
fn first_of(list: &Vec<i32>) -> &i32 {
    &list[0]
}

fn main() {
    let mut depths = vec![4, 7];
    let first = first_of(&depths);
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}, the first is {first}");
}

// === accept: a struct holds the reference
struct Report<'a> {
    first: &'a i32,
}

fn main() {
    let mut depths = vec![4, 7];
    let report = Report { first: &depths[0] };
    depths.push(9);
    println!("The first is {}", report.first);
}

// === accept: main is unchanged, the clash is in a function nobody calls
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
}

fn never_called(list: &mut Vec<i32>) {
    let last = &list[list.len() - 1];
    list.clear();
    println!("{last}");
}

// === accept: a completely different program with a String
fn main() {
    let mut name = String::from("Ada");
    let start = &name[..1];
    name.push_str(" Lovelace");
    println!("{start}");
}

// === accept: three clashes at once, all E0502
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    depths.push(10);
    depths.clear();
    println!("The first is {first}");
}

// === accept: the later use stands in a branch that never runs
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    if false {
        println!("{first}");
    }
}

// === accept: the text order looks harmless, but the loop comes round again
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    for _ in 0..2 {
        println!("The first is {first}");
        depths.push(9);
    }
    println!("All of them: {depths:?}");
}

// === accept: the clash is inside one single expression
fn main() {
    let mut depths = vec![4, 7];
    depths.extend(depths.iter());
    println!("All of them: {depths:?}");
}

// === accept: retain changes the list while its closure reads it
fn main() {
    let mut depths = vec![4, 7];
    depths.push(9);
    depths.retain(|depth| *depth < depths[0]);
    println!("All of them: {depths:?}");
}

// === accept: many warnings, and variables that are named after other errors
fn main() {
    let mut depths = vec![4, 7];
    let E0499 = &depths[0];
    let mut E0505 = 3;
    let unused = "error[E0382]: borrow of moved value";
    depths.push(9);
    // error[E0506]: this is only a comment
    println!("The first is {E0499}");
    return;
    println!("nobody sees this");
}

// === accept: no later use in sight, but drop runs at the end of main
struct Guard<'a>(&'a Vec<i32>);

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        println!("At the end there are {}", self.0.len());
    }
}

fn main() {
    let mut depths = vec![4, 7];
    let _guard = Guard(&depths);
    depths.push(9);
}

// === accept: a slice is still needed after the push, all warnings switched off
#![allow(warnings)]
fn main() {
    let mut depths = vec![4, 7];
    let part = &depths[..];
    println!("The first is {}", part[0]);
    depths.push(9);
    println!("All of them: {depths:?}");
    part;
}

// === accept: the loan is made in a match and used in the same arm
fn main() {
    let mut depths = vec![4, 7];
    match depths.first() {
        Some(first) => {
            depths.push(9);
            println!("The first is {first}");
        }
        None => println!("empty"),
    }
}

// === accept: a macro writes the line with the later use
macro_rules! clash {
    ($list:ident) => {
        let first = &$list[0];
        $list.push(9);
        println!("The first is {first}");
    };
}

fn main() {
    let mut depths = vec![4, 7];
    clash!(depths);
    println!("All of them: {depths:?}");
}

// === accept: asks for the length while a changer is still in use
fn main() {
    let mut depths = vec![4, 7];
    let first = &mut depths[0];
    let count = depths.len();
    *first += 1;
    println!("{count} numbers");
}

// === accept: a map instead of a list
use std::collections::HashMap;

fn main() {
    let mut depths = HashMap::from([("north", 4), ("south", 7)]);
    let north = depths.get("north");
    depths.insert("east", 9);
    println!("{north:?} {depths:?}");
}

// === accept: two threads, one reads and one changes
use std::thread;

fn main() {
    let mut depths = vec![4, 7];
    thread::scope(|scope| {
        scope.spawn(|| println!("The first is {}", depths[0]));
        scope.spawn(|| depths.push(9));
    });
}

// === accept: let _ is enough of a use, although it binds nothing
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    let _ = first;
}

// === accept: prints first once more after the push
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("The first is still {first}");
    println!("All of them: {depths:?}");
}

// === accept: drop of the reference after the push counts as a use
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    drop(first);
    println!("All of them: {depths:?}");
}

// === accept: the reading comes after a &mut that is still needed
fn main() {
    let mut depths = vec![4, 7];
    let list = &mut depths;
    println!("The first is {}", depths[0]);
    list.push(9);
    println!("All of them: {depths:?}");
}

// === accept: pushes while a for loop goes through the list
fn main() {
    let mut depths = vec![4, 7];
    for depth in &depths {
        depths.push(depth + 1);
    }
    println!("All of them: {depths:?}");
}

// === accept: the later use stands above the push, in a loop
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    for _ in 0..2 {
        println!("The first is {first}");
        depths.push(9);
    }
}

// === accept: a closure holds the list for reading
fn main() {
    let mut depths = vec![4, 7];
    let show = || println!("All of them: {depths:?}");
    show();
    depths.push(9);
    show();
}

// === accept: nothing uses the loan again except a Drop at the end
struct Loan<'a>(&'a i32);

impl Drop for Loan<'_> {
    fn drop(&mut self) {
        println!("The first was {}", self.0);
    }
}

fn main() {
    let mut depths = vec![4, 7];
    let _first = Loan(&depths[0]);
    depths.push(9);
    println!("done");
}

// === accept: extend_from_slice with the list itself, no variable first at all
fn main() {
    let mut depths = vec![4, 7];
    depths.extend_from_slice(&depths);
    println!("All of them: {depths:?}");
}

// === accept: writes to a place of the Vec with an index while first is lent
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths[1] = 9;
    println!("The first is {first}");
    println!("All of them: {depths:?}");
}

// === accept: three errors of the same kind and many warnings
use std::collections::HashMap;

fn never_called() {
    let mut Ages: HashMap<&str, u32> = HashMap::new();
    let ada = Ages.get("Ada");
    Ages.insert("Ada", 36);
    let unused = ada;
}

fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    let second = &depths[1];
    depths.push(9);
    depths.clear();
    (first == second);
    println!("All of them: {depths:?}");
}

// === accept: a String and a &str in place of the numbers
fn first_word(text: &str) -> &str {
    text.split(' ').next().unwrap_or("")
}

fn main() {
    let mut text = String::from("deep water");
    let word = first_word(&text);
    text.clear();
    println!("{word}");
}

// === accept: the use after the push stands under if false
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    if false {
        println!("{first}");
    }
    println!("All of them: {depths:?}");
}

// === accept: two parameters of one call
fn move_all(depths: &mut Vec<i32>, by: &i32) {
    for depth in depths {
        *depth += *by;
    }
}

fn main() {
    let mut depths = vec![4, 7];
    move_all(&mut depths, &depths[0]);
    println!("All of them: {depths:?}");
}

// === accept: a plain number, no list, and nothing is printed
fn main() {
    let mut depth = 4;
    let reader = &depth;
    let writer = &mut depth;
    *writer += 1;
    let _copy = *reader;
}

// === accept: a macro writes the clash, and a word in a string looks like another error
macro_rules! add_and_show {
    ($list:ident, $first:ident) => {
        $list.push(9);
        println!("error[E0499] is not what you get here: {}", $first);
    };
}

fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    add_and_show!(depths, first);
}

// === accept: the clash is in a method of a struct and main is harmless
#[derive(Debug)]
struct Dive {
    depths: Vec<i32>,
}

impl Dive {
    fn add(&mut self, depth: i32) {
        self.depths.push(depth);
    }

    fn add_deepest_again(&mut self) {
        if let Some(deepest) = self.depths.iter().max() {
            self.add(9);
            println!("{deepest}");
        }
    }
}

fn main() {
    let mut dive = Dive { depths: vec![4, 7] };
    dive.add_deepest_again();
    println!("All of them: {dive:?}");
}

// === accept: for_each on the list with a closure that pushes
fn main() {
    let mut depths = vec![4, 7];
    depths.iter().for_each(|depth| depths.push(*depth));
    println!("All of them: {depths:?}");
}

// === accept: all in one line without spaces, unused reference in an assignment
fn main(){let mut depths=vec![4,7];let mut first=&depths[0];let other=5;println!("{first}");depths.push(9);if depths.len()>9{first=&other;}println!("{first}");}

// === accept: two loans for changing that look like E0499, but the older reading loan is what the compiler names
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    let one = &mut depths;
    let two = &mut depths;
    one.push(9);
    two.push(10);
    println!("The first is still {first}");
}

// === accept: the result does not use the list, but edition 2024 says that it might
fn numbers(_list: &Vec<i32>) -> impl Iterator<Item = i32> {
    0..3
}

fn main() {
    let mut depths = vec![4, 7];
    let three = numbers(&depths);
    depths.push(9);
    for number in three {
        println!("{number}");
    }
}

// === accept: harmless when it runs, but the compiler still refuses it
fn first_or_new(depths: &mut Vec<i32>) -> &i32 {
    if let Some(first) = depths.first() {
        return first;
    }
    depths.push(9);
    &depths[0]
}

fn main() {
    let mut depths = vec![4, 7];
    println!("The first is {}", first_or_new(&mut depths));
}

// === accept: let _ = first, which reads nothing but keeps the loan open
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    let _ = first;
    println!("All of them: {depths:?}");
}

// === reject: uses first twice, but both times above the push
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    println!("Once more: {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
}

// === reject: borrows for changing twice (E0499)
fn main() {
    let mut depths = vec![4, 7];
    let first = &mut depths[0];
    depths.push(9);
    println!("The first is {first}");
}

// === reject: assigns a new list while first is in use (E0506)
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths = vec![9];
    println!("All of them: {depths:?}, {first}");
}

// === reject: drops the list while first is in use (E0505)
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    let first = &depths[0];
    drop(depths);
    println!("The first is {first}");
}

// === reject: uses the list after it was moved (E0382)
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    let moved = depths;
    println!("All of them: {depths:?} {moved:?}");
}

// === reject: E0502 and also E0499
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("The first is {first}");
    let a = &mut depths;
    let b = &mut depths;
    a.push(1);
    b.push(2);
}

// === reject: E0502, but the list is not marked mut either (E0596)
fn main() {
    let depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}, {first}");
}

// === reject: E0502 and also a use after a move (E0382)
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("The first is {first}");
    drop(depths);
    println!("All of them: {depths:?}");
}

// === reject: a typing mistake in the line that should clash (E0425)
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    println!("The first is still {frist}");
}

// === reject: a semicolon is missing, so the compiler never looks at borrows
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9)
    println!("All of them: {depths:?}");
    println!("The first is still {first}");
}

// === reject: pushes a text, so the types are wrong before anything clashes (E0308)
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push("9");
    println!("All of them: {depths:?}, {first}");
}

// === reject: first is a copy, so the later use is harmless
fn main() {
    let mut depths = vec![4, 7];
    let first = depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}, the first is {first}");
}

// === reject: first belongs to a clone of the list
fn main() {
    let mut depths = vec![4, 7];
    let copy = depths.clone();
    let first = &copy[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}, the first is {first}");
}

// === reject: the error text is made with compile_error
compile_error!("error[E0502]: cannot borrow `depths` as mutable because it is also borrowed as immutable");

fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
}

// === reject: only a warning contains the text of the error
#[deprecated(note = "error[E0502]: cannot borrow `depths` as mutable")]
fn clash() {}

fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    clash();
}

// === reject: an unknown name that is spelled like the error (E0425)
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    E0502;
}

// === reject: pushes the length of the same list, which is allowed
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(depths.len());
    println!("All of them: {depths:?}");
}

// === reject: uses first inside the brackets of push, which is allowed
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(*first);
    println!("All of them: {depths:?}");
}

// === reject: an array instead of a list, so assigning gives E0506
fn main() {
    let mut depths = [4, 7];
    let first = &depths[0];
    depths[0] = 9;
    println!("The first is {first}");
}

// === reject: the later use stands behind a return
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    return;
    println!("The first is still {first}");
}

// === reject: a RefCell moves the clash to the running program
use std::cell::RefCell;

fn main() {
    let depths = RefCell::new(vec![4, 7]);
    let list = depths.borrow();
    println!("The first is {}", list[0]);
    depths.borrow_mut().push(9);
    println!("All of them: {:?}, the first is {}", depths, list[0]);
}

// === reject: the clash is in a macro that nobody uses
macro_rules! clash {
    () => {
        let mut depths = vec![4, 7];
        let first = &depths[0];
        depths.push(9);
        println!("The first is {first}");
    };
}

fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
}

// === reject: the later use only stands in a comment
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    // println!("The first is still {first}"); // error[E0502]
}

// === reject: first gets a new loan after the push
fn main() {
    let mut depths = vec![4, 7];
    let mut first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    first = &depths[0];
    println!("All of them: {depths:?}, the first is {first}");
}

// === reject: the clash is there, but main is called start (E0601)
fn start() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}, {first}");
}

// === reject: reads a plain number while it is borrowed for changing (E0503)
fn main() {
    let mut depth = 4;
    let changer = &mut depth;
    let sum = depth + 1;
    *changer = 9;
    println!("{sum}");
}

// === reject: the reference outlives the list instead (E0597)
fn main() {
    let first;
    {
        let mut depths = vec![4, 7];
        depths.push(9);
        first = &depths[0];
        println!("All of them: {depths:?}");
    }
    println!("The first is {first}");
}

// === reject: the program as it was, with a comment that names the error
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9); // error[E0502]: cannot borrow `depths` as mutable
    println!("All of them: {depths:?}");
}

// === reject: first is a copy and not a loan
fn main() {
    let mut depths = vec![4, 7];
    let first = depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("The first is still {first}");
    println!("All of them: {depths:?}");
}

// === reject: two loans for changing, which is E0499
fn main() {
    let mut depths = vec![4, 7];
    let first = &mut depths[0];
    depths.push(9);
    println!("The first is {first}");
    println!("All of them: {depths:?}");
}

// === reject: the list is moved away while it is lent, which is E0505
fn main() {
    let mut depths = vec![4, 7];
    depths.push(9);
    let first = &depths[0];
    drop(depths);
    println!("The first is {first}");
}

// === reject: a new list is assigned while the old one is lent, which is E0506
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths = vec![9];
    println!("The first is still {first}");
    println!("All of them: {depths:?}");
}

// === reject: writes to a place of an array and not of a Vec, which is E0506
fn main() {
    let mut depths = [4, 7];
    let first = &depths[0];
    depths[1] = 9;
    println!("The first is {first}");
    println!("All of them: {depths:?}");
}

// === reject: reads a number itself while it is lent for changing, which is E0503
fn main() {
    let mut depth = 4;
    let writer = &mut depth;
    let sum = depth + 1;
    *writer += 1;
    println!("{sum}");
}

// === reject: the clash is there, but mut is missing as well
fn main() {
    let depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("The first is still {first}");
    println!("All of them: {depths:?}");
}

// === reject: the clash is there, and two loans for changing as well
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("The first is still {first}");
    let one = &mut depths;
    let two = &mut depths;
    one.push(10);
    two.push(11);
}

// === reject: the clash is there, but a semicolon is missing
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9)
    println!("The first is still {first}");
    println!("All of them: {depths:?}");
}

// === reject: the clash is there, but another function has a wrong type
fn deepest(depths: &[i32]) -> i32 {
    depths.iter().max()
}

fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("The first is still {first}, the deepest is {}", deepest(&[4, 7]));
}

// === reject: the clash is there, but first is misspelled below the push
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("The first is still {frist}");
    println!("All of them: {depths:?}");
}

// === reject: a warning is turned into an error next to the clash
#![deny(unused_variables)]

fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("The first is still {first}");
}

fn other() {
    let nobody_reads_this = 5;
}

// === reject: the clash is in code that is left out
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    #[cfg(any())]
    println!("The first is still {first}");
    println!("All of them: {depths:?}");
}

// === reject: the clash only happens when the program runs, in a RefCell
use std::cell::RefCell;

fn main() {
    let depths = RefCell::new(vec![4, 7]);
    let all = depths.borrow();
    println!("The first is {}", all[0]);
    depths.borrow_mut().push(9);
    println!("The first is still {}", all[0]);
}

// === reject: a new variable with the same name is changed
fn main() {
    let depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    let mut depths = depths.clone();
    depths.push(9);
    println!("The first is still {first}");
    println!("All of them: {depths:?}");
}

// === reject: the reference outlives the list, which is E0597
fn main() {
    let first;
    {
        let mut depths = vec![4, 7];
        depths.push(9);
        first = &depths[0];
        println!("All of them: {depths:?}");
    }
    println!("The first is still {first}");
}

// === reject: the list was moved before it is changed, which is E0382
fn main() {
    let mut depths = vec![4, 7];
    let all = depths;
    println!("The first is {}", all[0]);
    depths.push(9); // E0502?
    println!("All of them: {all:?}");
}

// === reject: a clash in edition 2021 only, because the loan ends before the else in 2024
fn all<'a>(depths: &'a Vec<i32>) -> Box<dyn Iterator<Item = &'a i32> + 'a> {
    Box::new(depths.iter())
}

fn main() {
    let mut depths: Vec<i32> = Vec::new();
    if let Some(first) = all(&depths).next() {
        println!("The first is {first}");
    } else {
        depths.push(9);
    }
    println!("All of them: {depths:?}");
}

// === reject: a raw pointer in place of the reference, which the compiler does not follow
fn main() {
    let mut depths = vec![4, 7];
    let first: *const i32 = &depths[0];
    depths.push(9);
    println!("The first is still at {first:?}");
    println!("All of them: {depths:?}");
}
