// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: prints the old variable instead of the new one
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{ticket}");
}

// === accept: gives the same ticket to two holders
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let second_holder = ticket;
    println!("{holder} and {second_holder}");
}

// === accept: gives the ticket away in every round of a loop
fn main() {
    let ticket = String::from("A7");
    for round in 1..=2 {
        let holder = ticket;
        println!("{round}: {holder}");
    }
}

// === accept: passes the ticket to a function and prints it afterwards
fn main() {
    let ticket = String::from("A7");
    check(ticket);
    println!("still mine? {ticket}");
}

fn check(holder: String) {
    println!("{holder}");
}

// === accept: moves the ticket into a closure and asks for its length later
fn main() {
    let ticket = String::from("A7");
    let show = move || println!("{ticket}");
    show();
    println!("{}", ticket.len());
}

// === accept: gives the ticket away in only one branch and uses it after the if
fn main() {
    let ticket = String::from("A7");
    let sold = ticket.len() > 5;

    if sold {
        let holder = ticket;
        println!("sold to {holder}");
    }

    // at run time it would never have been sold, but the compiler does not know
    println!("{ticket}");
}

// === accept: uses the ticket up with the plus sign
fn main() {
    let ticket = String::from("A7");
    let holder = ticket + " (window seat)";
    println!("{holder}");
    println!("{ticket}");
}

// === accept: puts the ticket in a list and compares the old variable afterwards
fn main() {
    let ticket = String::from("A7");
    let holders = vec![ticket];
    if ticket == "A7" {
        println!("{holders:?}");
    }
}

// === accept: moves one field out of a struct and then prints the whole struct
#[derive(Debug)]
struct Ticket {
    seat: String,
    price: u32,
}

fn main() {
    let ticket = Ticket { seat: String::from("A7"), price: 12 };
    let holder = ticket.seat;
    println!("{holder}");
    println!("{:?}", ticket);
}

// === accept: loops over a list of tickets and counts the list afterwards
fn main() {
    let tickets = vec![String::from("A7"), String::from("A8")];
    for ticket in tickets {
        println!("{ticket}");
    }
    println!("that were {} tickets", tickets.len());
}

// === accept: takes the ticket out of an option with a pattern and prints the option
fn main() {
    let ticket = Some(String::from("A7"));
    if let Some(holder) = ticket {
        println!("{holder}");
    }
    println!("{ticket:?}");
}

// === accept: calls a method that uses up the ticket two times
struct Ticket(String);

impl Ticket {
    fn redeem(self) -> String {
        self.0
    }
}

fn main() {
    let ticket = Ticket(String::from("A7"));
    let holder = ticket.redeem();
    println!("{holder}");
    // one ticket, two visits
    let again = ticket.redeem();
    println!("{again}");
}

// === accept: calls a closure twice that can give the ticket away only once
fn main() {
    let ticket = String::from("A7");
    let give = move || ticket;
    let holder = give();
    let other = give();
    println!("{holder} {other}");
}

// === accept: moves the ticket into a thread and prints it in main
use std::thread;

fn main() {
    let ticket = String::from("A7");
    let worker = thread::spawn(move || {
        println!("thread has {ticket}");
    });
    worker.join().unwrap();
    println!("main has {ticket}");
}

// === accept: changes the old variable after the move
fn main() {
    let mut ticket = String::from("A7");
    let holder = ticket;
    ticket.push_str("-b");
    println!("{holder}");
}

// === accept: print the ticket after moving it to the holder
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder} {ticket}");
}

// === accept: move the ticket into a second variable twice
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let other = ticket;
    println!("{holder}{other}");
}

// === accept: pass the ticket by value to a function then read it
fn keep(_: String) {}

fn main() {
    let ticket = String::from("A7");
    keep(ticket);
    println!("{}", ticket.len());
}

// === accept: drop then print
fn main() {
    let ticket = String::from("A7");
    drop(ticket);
    println!("{ticket}");
}

// === accept: move closure captures the holder which is then used
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let show = move || println!("{holder}");
    show();
    println!("{holder}");
}

// === accept: moved inside a loop on every round
fn main() {
    let ticket = String::from("A7");
    for _ in 0..2 {
        let holder = ticket;
        println!("{holder}");
    }
}

// === accept: moved in one branch only and used afterwards
fn main() {
    let ticket = String::from("A7");
    if std::env::args().count() > 1 {
        let holder = ticket;
        println!("{holder}");
    }
    println!("{ticket}");
}

// === accept: consuming method called before another use
fn main() {
    let ticket = String::from("A7");
    let bytes = ticket.into_bytes();
    println!("{bytes:?} {ticket}");
}

// === accept: plus operator consumes the left string
fn main() {
    let ticket = String::from("A7");
    let holder = ticket + "!";
    println!("{holder} {ticket}");
}

// === accept: partial move out of a struct then use of the whole
#[derive(Debug)]
struct Ticket {
    code: String,
}

fn main() {
    let ticket = Ticket { code: String::from("A7") };
    let holder = ticket.code;
    println!("{holder} {ticket:?}");
}

// === accept: for loop consumes a vector that is used later
fn main() {
    let tickets = vec![String::from("A7")];
    for ticket in tickets {
        println!("{ticket}");
    }
    println!("{}", tickets.len());
}

// === accept: match binding moves the string out of an option
fn main() {
    let ticket = Some(String::from("A7"));
    match ticket {
        Some(holder) => println!("{holder}"),
        None => {}
    }
    println!("{ticket:?}");
}

// === accept: thread takes the ticket and main reads it
fn main() {
    let ticket = String::from("A7");
    let worker = std::thread::spawn(move || println!("{ticket}"));
    worker.join().unwrap();
    println!("{ticket}");
}

// === accept: generic function consumes a mutable reference twice
fn take<T>(_: T) {}

fn main() {
    let mut ticket = String::from("A7");
    let holder = &mut ticket;
    take(holder);
    holder.push('!');
}

// === accept: closure that gives its capture away is called twice
fn main() {
    let ticket = String::from("A7");
    let give = move || ticket;
    println!("{}", give());
    println!("{}", give());
}

// === accept: use the moved value after passing it to a function
fn show(text: String) {
    println!("{text}");
}

fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    show(holder);
    println!("{holder}");
}

// === accept: use the moved value after putting it in a vec
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let bag = vec![holder];
    println!("{holder} {bag:?}");
}

// === accept: into_bytes consumes the value
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let raw = holder.into_bytes();
    println!("{holder} {raw:?}");
}

// === accept: unwrap of an Option then reuse
fn main() {
    let ticket = String::from("A7");
    let slot = Some(ticket);
    let got = slot.unwrap();
    println!("{got} {slot:?}");
}

// === accept: match by value then reuse
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    match holder {
        h => println!("{h}"),
    }
    println!("{holder}");
}

// === accept: two moves of the same value
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let other = holder;
    println!("{holder} {other}");
}

// === accept: drop then use
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    drop(holder);
    println!("{holder}");
}

// === accept: move into a struct field then reuse
struct Stub {
    code: String,
}

fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let stub = Stub { code: holder };
    println!("{} {}", stub.code, holder);
}

// === accept: for loop consumes the vec
fn main() {
    let ticket = String::from("A7");
    let bag = vec![ticket];
    for item in bag {
        println!("{item}");
    }
    println!("{bag:?}");
}

// === accept: the old name is printed after the move
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
    println!("{ticket}");
}

// === accept: a move closure keeps the ticket and main still asks for its length
fn main() {
    let ticket = String::from("A7");
    let holder = move || println!("{ticket}");
    holder();
    println!("{}", ticket.len());
}

// === accept: a closure that gives its ticket away is called twice
fn main() {
    let ticket = String::from("A7");
    let give = move || ticket;
    let holder = give();
    let second = give();
    println!("{holder} {second}");
}

// === accept: one half of a pair is moved out and then the whole pair is printed
fn main() {
    let ticket = (String::from("A7"), 12);
    let holder = ticket.0;
    println!("{holder}");
    println!("{ticket:?}");
}

// === accept: into_bytes takes the ticket and it is read afterwards
fn main() {
    let ticket = String::from("A7");
    let holder = ticket.into_bytes();
    println!("{holder:?} was {}", ticket.as_str());
}

// === accept: a for loop takes the list and the list is counted afterwards
fn main() {
    let tickets = vec![String::from("A7"), String::from("B8")];
    for holder in tickets {
        println!("{holder}");
    }
    println!("{} tickets", tickets.len());
}

// === accept: a pattern moves the text out of an Option that is checked again
fn main() {
    let ticket = Some(String::from("A7"));
    if let Some(holder) = ticket {
        println!("{holder}");
    }
    println!("{}", ticket.is_some());
}

// === accept: a generic function returns its argument twice without a Copy bound
fn double<T>(ticket: T) -> (T, T) {
    (ticket, ticket)
}

fn main() {
    let ticket = String::from("A7");
    let (holder, second) = double(ticket);
    println!("{holder} {second}");
}

// === accept: a mutable reference is moved, not the text itself
fn main() {
    let mut ticket = String::from("A7");
    let first = &mut ticket;
    let holder = first;
    holder.push('!');
    first.push('?');
}

// === accept: the move sits in a branch that hardly ever runs
fn main() {
    let ticket = String::from("A7");
    if std::env::args().count() > 100 {
        let holder = ticket;
        println!("{holder}");
    }
    println!("{ticket}");
}

// === accept: a field is written after the whole struct has moved
struct Ticket {
    seat: String,
}

fn main() {
    let mut ticket = Ticket { seat: String::from("A7") };
    let holder = ticket;
    println!("{}", holder.seat);
    ticket.seat = String::from("B8");
}

// === accept: the ticket is sent over a channel and then dropped by hand
use std::sync::mpsc;

fn main() {
    let ticket = String::from("A7");
    let (desk, visitor) = mpsc::channel();
    desk.send(ticket).unwrap();
    let holder: String = visitor.recv().unwrap();
    println!("{holder}");
    drop(ticket);
}

// === accept: a binding takes the whole Option and its inside at once
fn main() {
    let ticket = Some(String::from("A7"));
    match ticket {
        whole @ Some(holder) => println!("{whole:?} {holder}"),
        None => println!("no ticket"),
    }
}

// === accept: struct update syntax moves the name out of the first ticket
#[derive(Debug)]
struct Ticket {
    name: String,
    seat: u8,
}

fn main() {
    let ticket = Ticket { name: String::from("A7"), seat: 1 };
    let holder = Ticket { seat: 2, ..ticket };
    println!("{holder:?}");
    println!("{ticket:?}");
}

// === accept: a counted pointer is moved instead of cloned
use std::rc::Rc;

fn main() {
    let ticket = Rc::new(String::from("A7"));
    let holder = ticket;
    println!("{holder}");
    println!("{}", Rc::strong_count(&ticket));
}

// === accept: an iterator over the characters is used up twice
fn main() {
    let ticket = String::from("A7");
    let holder = ticket.chars();
    println!("{}", holder.count());
    println!("{:?}", holder.last());
}

// === accept: the plus operator swallows the ticket
fn main() {
    let ticket = String::from("A7");
    let holder = ticket + "!";
    println!("{holder}");
    println!("{}", ticket + "?");
}

// === accept: pass to a function then print
fn keep(_t: String) {}

fn main() {
    let ticket = String::from("A7");
    keep(ticket);
    let holder = ticket;
    println!("{holder}");
}

// === accept: spawned thread takes the holder
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    std::thread::spawn(move || println!("{holder}")).join().unwrap();
    println!("{}", holder.len());
}

// === accept: consuming method then borrow
fn main() {
    let ticket = String::from("A7");
    let bytes = ticket.into_bytes();
    let n = ticket.len();
    println!("{bytes:?} {n}");
}

// === accept: moved in only one branch then used
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    if holder.len() > 1 {
        let _gone = holder;
    }
    println!("{holder}");
}

// === accept: put in a vector and then read the original
fn main() {
    let ticket = String::from("A7");
    let mut pile = Vec::new();
    pile.push(ticket);
    let holder = &ticket;
    println!("{holder} {pile:?}");
}

// === accept: struct field takes the ticket
struct Stub {
    code: String,
}

fn main() {
    let ticket = String::from("A7");
    let stub = Stub { code: ticket };
    println!("{} {ticket}", stub.code);
}

// === accept: partly moved tuple used as a whole
fn main() {
    let pair = (String::from("A7"), 1);
    let holder = pair.0;
    let whole = pair;
    println!("{holder} {}", whole.1);
}

// === accept: for loop consumes a list of tickets
fn main() {
    let tickets = vec![String::from("A7")];
    for holder in tickets {
        println!("{holder}");
    }
    println!("{}", tickets.len());
}

// === accept: own type without Copy used after assignment
struct Ticket(u32);

fn main() {
    let ticket = Ticket(7);
    let holder = ticket;
    println!("{} {}", holder.0, ticket.0);
}

// === accept: the ticket is given away again in every round of a loop
fn main() {
    let ticket = String::from("A7");
    let mut holders = Vec::new();
    for _ in 0..3 {
        holders.push(ticket);
    }
    println!("{holders:?}");
}

// === accept: a closure that gives its ticket away is called twice (2)
fn main() {
    let ticket = String::from("A7");
    let give = move || ticket;
    let holder = give();
    println!("{holder}");
    let holder = give();
    println!("{holder}");
}

// === accept: one field is taken out and then the whole is shown
#[derive(Debug)]
struct Ticket {
    row: String,
    seat: u8,
}

fn main() {
    let ticket = Ticket { row: String::from("A"), seat: 7 };
    let holder = ticket.row;
    println!("{holder}");
    println!("{}", ticket.seat);
    println!("{ticket:?}");
}

// === accept: a method uses the ticket up
fn main() {
    let ticket = String::from("A7");
    let holder = ticket.into_bytes();
    println!("{holder:?} {}", ticket.len());
}

// === accept: a thread takes the ticket along
use std::thread;

fn main() {
    let ticket = String::from("A7");
    let holder = thread::spawn(move || println!("{ticket}"));
    holder.join().unwrap();
    println!("Where is {ticket}?");
}

// === accept: the fault is in a module that main never uses
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
}

mod cinema {
    pub mod desk {
        #[allow(dead_code)]
        pub(crate) fn sell(ticket: String) -> (String, String) {
            (ticket, ticket)
        }
    }
}

// === accept: a generic function uses its value twice
fn twice<T>(ticket: T) -> [T; 2] {
    let holder = ticket;
    [holder, ticket]
}

fn main() {
    println!("{:?}", twice(7));
}

// === accept: the ticket is taken out of an Option by a match
fn main() {
    let ticket = Some(String::from("A7"));
    match ticket {
        Some(holder) => println!("{holder}"),
        None => println!("nobody"),
    }
    assert!(ticket.is_some());
}

// === accept: the ticket is given away in only one branch of an if
fn main() {
    let ticket = String::from("A7");
    let generous = std::env::args().count() > 100;
    if generous {
        let holder = ticket;
        println!("{holder}");
    }
    println!("{ticket}");
}

// === accept: a macro writes the faulty line
macro_rules! show {
    ($($thing:ident),*) => { $( println!("{}", $thing); )* };
}

fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    show!(holder, ticket);
}

// === accept: many warnings, and comments that mention other error codes
#![warn(clippy::all, unused, missing_docs)]

#[deprecated(note = "this used to give error[E0505]: cannot move out of `ticket`")]
fn old_desk() {}

fn main() {
    let Unused = 1;
    let mut ticket = String::from("A7");
    let holder = ticket;
    old_desk();
    println!("{ticket}"); // error[E0382], not error[E0425] or error[E0308]
    return;
    println!("{holder}");
}

// === accept: an own type called String, and not one text in the program
struct String;

impl String {
    fn from(_: i32) -> Self {
        String
    }
}

fn main() {
    let ticket = String::from(7);
    let _holder = ticket;
    let _second = ticket;
}

// === accept: writes into a part of a pair that was given away
fn main() {
    let mut ticket = (String::from("A"), 7);
    let holder = ticket;
    ticket.1 = 8;
    println!("{holder:?}");
}

// === accept: a changeable reference is given away, and the text itself is not
fn main() {
    let mut ticket = String::from("A7");
    let pen = &mut ticket;
    let holder = pen;
    holder.push('!');
    pen.push('?');
    println!("{ticket}");
}

// === accept: function takes it
fn eat(_t: String) {}
fn main() {
 let ticket = String::from("A7");
 let holder = ticket;
 eat(ticket);
 println!("{holder}");
}

// === accept: len after move
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder} {}", ticket.len());
}

// === accept: borrow after move
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let r = &ticket;
    println!("{holder} {r}");
}

// === accept: loop
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    for _ in 0..2 { drop(holder); }
}

// === accept: clone after
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let c = ticket.clone();
    println!("{holder}{c}");
}

// === accept: closure
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let f = move || println!("{holder}");
    f();
    println!("{holder}");
}

// === accept: two E0382
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{ticket}");
    println!("{ticket} {holder}");
}

// === accept: old format style
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{}", ticket);
}

// === accept: Two uses after the move, so two E0382 errors
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let second = ticket;
    let third = ticket;
    println!("{holder} {second} {third}");
}

// === accept: Two separate mistakes of the same kind
fn main() {
    let ticket = String::from("A7");
    let coat = String::from("red scarf");
    let holder = ticket;
    let owner = coat;
    println!("{ticket} {coat}");
    println!("{holder} {owner}");
}

// === accept: A completely different program
fn total(numbers: Vec<i32>) -> i32 {
    numbers.iter().sum()
}

fn main() {
    let numbers = vec![1, 2, 3];
    let sum = total(numbers);
    println!("{sum} is the sum of {numbers:?}");
}

// === accept: The mistake is in a function that nobody calls
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
}

fn broken() {
    let ticket = String::from("B8");
    let holder = ticket;
    println!("{ticket} {holder}");
}

// === accept: an earlier solution, drop
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    drop(holder);
    println!("{holder}");
}

// === reject: uses a number, which is copied and not moved, so it compiles
fn main() {
    let ticket = 7;
    let holder = ticket;
    println!("{ticket} {holder}");
}

// === reject: uses a text literal without String, which is copied, so it compiles
fn main() {
    let ticket = "A7";
    let holder = ticket;
    println!("{holder}");
    println!("{ticket}");
}

// === reject: clones the ticket, so both variables are fine and it compiles
fn main() {
    let ticket = String::from("A7");
    let holder = ticket.clone();
    println!("{ticket}");
    println!("{holder}");
}

// === reject: only lends the ticket to the holder, so it compiles
fn main() {
    let ticket = String::from("A7");
    let holder = &ticket;
    println!("{holder}");
    println!("{ticket}");
}

// === reject: prints the old variable before the move, so it compiles
fn main() {
    let ticket = String::from("A7");
    println!("{ticket}");
    let holder = ticket;
    println!("{holder}");
}

// === reject: gives the ticket to an underscore, which does not move it, so it compiles
fn main() {
    let ticket = String::from("A7");
    let _ = ticket; // moved into nothing
    println!("{ticket}");
}

// === reject: moves the ticket to a new variable with the same name, so it compiles
fn main() {
    let ticket = String::from("A7");
    let ticket = ticket;
    println!("{ticket}");
}

// === reject: moves inside a loop that stops after the first round, so it compiles
fn main() {
    let ticket = String::from("A7");
    loop {
        let holder = ticket;
        println!("{holder}");
        break;
    }
}

// === reject: puts a new ticket into the old variable before using it, so it compiles
fn main() {
    let mut ticket = String::from("A7");
    let holder = ticket;
    ticket = String::from("B8");
    println!("{holder}");
    println!("{ticket}");
}

// === reject: moves the ticket while it is still lent out, which is error E0505
fn main() {
    let ticket = String::from("A7");
    let look = &ticket;
    let holder = ticket;
    println!("{holder}");
    println!("{look}");
}

// === reject: uses a ticket that never got a value, which is error E0381
fn main() {
    let ticket: String;
    let holder = ticket;
    println!("{holder}");
}

// === reject: uses the moved ticket but also assigns to it without mut, which adds error E0384
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{ticket}");
    ticket = String::from("B8");
    println!("{holder} {ticket}");
}

// === reject: uses the holder outside of its block, which is error E0425
fn main() {
    let ticket = String::from("A7");
    {
        let holder = ticket;
    }
    println!("{holder}");
}

// === reject: takes a ticket out of a list by its index, which is error E0507
fn main() {
    let tickets = vec![String::from("A7")];
    let holder = tickets[0];
    println!("{holder}");
    println!("{tickets:?}");
}

// === reject: gives a String to a function that wants a reference, which is error E0308
fn main() {
    let ticket = String::from("A7");
    show(ticket);
    println!("{ticket}");
}

fn show(holder: &String) {
    println!("{holder}");
}

// === reject: program left unchanged
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
}

// === reject: string slice is copied so using it again is fine
fn main() {
    let ticket = "A7";
    let holder = ticket;
    println!("{holder} {ticket}");
}

// === reject: clone moved so the original stays usable
fn main() {
    let ticket = String::from("A7");
    let holder = ticket.clone();
    println!("{holder} {ticket}");
}

// === reject: holder only borrows the ticket
fn main() {
    let ticket = String::from("A7");
    let holder = &ticket;
    println!("{holder} {ticket}");
}

// === reject: integer ticket is Copy
fn main() {
    let ticket = 7;
    let holder = ticket;
    println!("{holder} {ticket}");
}

// === reject: move while borrowed gives E0505 instead
fn main() {
    let ticket = String::from("A7");
    let view = &ticket;
    let holder = ticket;
    println!("{view} {holder}");
}

// === reject: moving out of a vector by index gives E0507
fn main() {
    let tickets = vec![String::from("A7")];
    let holder = tickets[0];
    println!("{holder}");
}

// === reject: second assignment to an immutable variable gives E0384
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
    holder = String::from("B2");
    println!("{holder}");
}

// === reject: misspelled name gives E0425
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holdr}");
}

// === reject: use after move together with a type error
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let count: u32 = "one";
    println!("{holder} {ticket} {count}");
}

// === reject: use after move together with a change to an immutable string
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    holder.push('!');
    println!("{holder} {ticket}");
}

// === reject: use after move in a function that also moves while borrowed
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder} {ticket}");
    let view = &holder;
    let last = holder;
    println!("{view} {last}");
}

// === reject: use after move written in a test that a normal build skips
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn moved() {
        let ticket = String::from("A7");
        let _holder = ticket;
        println!("{ticket}");
    }
}

// === reject: shadowing makes a new ticket after the move
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let ticket = holder.clone();
    println!("{holder} {ticket}");
}

// === reject: clone instead of move (compiles)
fn main() {
    let ticket = String::from("A7");
    let holder = ticket.clone();
    println!("{ticket} {holder}");
}

// === reject: type annotation mismatch (E0308)
fn main() {
    let ticket = String::from("A7");
    let holder: &str = ticket;
    println!("{holder}");
}

// === reject: mutable borrow while printing (E0502)
fn main() {
    let mut ticket = String::from("A7");
    let holder = &mut ticket;
    println!("{ticket}");
    holder.push('x');
}

// === reject: push on a binding not marked mut (E0596)
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    holder.push('x');
    println!("{holder}");
}

// === reject: misspelled variable name (E0425)
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{hold}");
}

// === reject: move error plus a type error (two errors)
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{ticket} {holder}");
    let count: u8 = "two";
}

// === reject: missing semicolon (syntax error)
fn main() {
    let ticket = String::from("A7");
    let holder = ticket println!("{holder}");
}

// === reject: as_str borrow, no move (compiles)
fn main() {
    let ticket = String::from("A7");
    let holder = ticket.as_str();
    println!("{holder}");
}

// === reject: the ticket is cloned, so both names stay usable and it compiles
fn main() {
    let ticket = String::from("A7");
    let holder = ticket.clone();
    println!("{holder}");
    println!("{ticket}");
}

// === reject: mem::take leaves an empty text behind, which may be used
fn main() {
    let mut ticket = String::from("A7");
    let holder = std::mem::take(&mut ticket);
    println!("{holder}");
    println!("{ticket}");
}

// === reject: the second use comes after a return and is never checked
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
    return;
    println!("{ticket}");
}

// === reject: only one field of the pair moves and the other one is read
fn main() {
    let ticket = (String::from("A7"), String::from("row 3"));
    let holder = ticket.0;
    println!("{holder}");
    println!("{}", ticket.1);
}

// === reject: dropping a reference drops nothing, so the ticket is still there
fn main() {
    let ticket = String::from("A7");
    let holder = &ticket;
    drop(holder);
    println!("{ticket}");
}

// === reject: the ticket is moved while it is borrowed, which is E0505
fn main() {
    let ticket = String::from("A7");
    let holder = &ticket;
    drop(ticket);
    println!("{holder}");
}

// === reject: pushing to the moved ticket also reports that it is not marked mut
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
    ticket.push('!');
}

// === reject: a type that cleans up on drop does not let its field go, which is E0509
struct Ticket {
    seat: String,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        println!("ticket {} is torn up", self.seat);
    }
}

fn main() {
    let ticket = Ticket { seat: String::from("A7") };
    let holder = ticket.seat;
    println!("{holder}");
    println!("{}", ticket.seat);
}

// === reject: a thread without the word move only borrows the ticket, which is E0373
fn main() {
    let ticket = String::from("A7");
    let holder = std::thread::spawn(|| println!("{ticket}"));
    holder.join().unwrap();
}

// === reject: ticket given a new value before use so it compiles
fn main() {
    let mut ticket = String::from("A7");
    let holder = ticket;
    ticket = String::from("B2");
    println!("{holder} {ticket}");
}

// === reject: panics at run time instead of failing to compile
fn main() {
    let mut ticket = Some(String::from("A7"));
    let holder = ticket.take();
    let again = ticket.unwrap();
    println!("{holder:?} {again}");
}

// === reject: misspelled name gives E0425 (2)
fn main() {
    let ticket = String::from("A7");
    let holder = tikcet;
    println!("{holder}");
}

// === reject: moving out of a reference gives E0507
fn main() {
    let ticket = String::from("A7");
    let view = &ticket;
    let holder = *view;
    println!("{holder}");
}

// === reject: moving out of a vector by index gives E0507 (2)
fn main() {
    let tickets = vec![String::from("A7")];
    let holder = tickets[0];
    println!("{holder} {tickets:?}");
}

// === reject: two mutable borrows give E0499
fn main() {
    let mut ticket = String::from("A7");
    let a = &mut ticket;
    let b = &mut ticket;
    a.push('1');
    b.push('2');
}

// === reject: wrong type hides the use after move behind E0308
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let n: u32 = holder;
    println!("{n} {ticket}");
}

// === reject: use after move together with an unknown name
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder} {ticket} {seat}");
}

// === reject: the ticket is a number, which is copied, so it compiles
fn main() {
    let ticket = 7;
    let holder = ticket;
    println!("{holder}");
    println!("{ticket}");
}

// === reject: a spelling mistake gives an unknown name, E0425
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
    println!("{tickets}");
}

// === reject: the ticket is moved out of a list, E0507
fn main() {
    let tickets = vec![String::from("A7"), String::from("A8")];
    let holder = tickets[0];
    println!("{holder}");
    println!("{tickets:?}");
}

// === reject: E0382 together with a second assignment to a variable without mut, E0384
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
    println!("{ticket}");
    holder = String::from("B8");
    println!("{holder}");
}

// === reject: E0382 together with a wrong type in another function, E0308
fn price() -> u32 {
    "7 euros"
}

fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder} {ticket}");
}

// === reject: a warning about an unused variable is turned into a second error
#![deny(unused_variables)]

fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{ticket}");
}

// === reject: E0382 together with a syntax error, because a semicolon is missing
fn main() {
    let ticket = String::from("A7");
    let holder = ticket
    println!("{holder}");
    println!("{ticket}");
}

// === reject: the variable gets a new ticket before it is used again, so it compiles
fn main() {
    let mut ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
    ticket = String::from("B8");
    println!("{ticket}");
}

// === reject: the second use fails while the program runs and not in the compiler
fn main() {
    let mut ticket = Some(String::from("A7"));
    let holder = ticket.take().unwrap();
    println!("{holder}");
    println!("{}", ticket.unwrap());
}

// === reject: the branch that moves the ticket also ends the program, so it compiles
fn main() {
    let ticket = String::from("A7");
    if ticket.len() > 5 {
        let holder = ticket;
        println!("{holder}");
        return;
    }
    println!("{ticket}");
}

// === reject: only a reference is dropped, so the ticket still works and it compiles
fn main() {
    let ticket = String::from("A7");
    drop(&ticket);
    println!("{ticket}");
}

// === reject: the ticket is gone at the end of the block while it is still borrowed, E0597
fn main() {
    let holder;
    {
        let ticket = String::from("A7");
        holder = &ticket;
    }
    println!("{holder}");
}

// === reject: E0382 together with a missing main function, E0601, because main got another name
fn broken() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder}");
    println!("{ticket}");
}

// === reject: swap lines
fn main() {
    let ticket = String::from("A7");
    println!("{holder}");
    let holder = ticket;
}

// === reject: missing semicolon
fn main() {
    let ticket = String::from("A7")
    let holder = ticket;
    println!("{holder}{ticket}");
}

// === reject: delete holder line
fn main() {
    let ticket = String::from("A7");
    println!("{ticket}");
}

// === reject: empty file


// === reject: error text faked with compile_error
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    compile_error!("error[E0382]: borrow of moved value");
}
