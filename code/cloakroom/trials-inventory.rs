// More right and wrong answers for the course check to try. Learners never see this file.

// The rest of the project, which is the same for every answer here.
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    room
}

pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let c = room.remove(number);
    (room, c)
}

// === accept: clones the whole list before giving the room back
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    (room, list)
}

// === accept: loops over the borrowed room and pushes a clone of every coat
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for coat in &room {
        list.push(coat.clone());
    }
    return (room, list);
}

// === accept: maps every coat to a newly formatted text
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list: Vec<String> = room.iter().map(|coat| format!("{coat}")).collect();
    (room, list)
}

// === accept: returns early for an empty room and otherwise copies with to_vec
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    if room.is_empty() {
        return (room, vec![]);
    }
    let everything = &room[0..room.len()];
    let list = everything.to_vec();
    (room, list)
}

// === accept: extends an empty list from the room, with debug printing
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut office: Vec<String> = Vec::with_capacity(room.len());
    println!("office before: {office:?}");
    office.extend_from_slice(&room);
    println!("office after: {office:?}");
    (room, office)
}

// === accept: counts through the room with while and makes a String from each text
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list: Vec<String> = vec![];
    let mut i = 0;
    while i < room.len() {
        let text: &str = room[i].as_str();
        list.push(String::from(text));
        i = i + 1;
    }
    (room, list)
}

// === accept: makes a list of empty texts first and then fills in each place
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = vec![String::new(); room.len()];
    for (i, coat) in room.iter().enumerate() {
        list[i] = coat.to_owned();
    }
    (room, list)
}

// === accept: copies every coat character by character
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for coat in room.iter() {
        let mut copy = String::new();
        for c in coat.chars() { copy.push(c); }
        list.push(copy);
    }
    (room, list)
}

// === accept: a helper that copies the first coat and calls itself for the rest
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = copy_all(&room);
    (room, list)
}

fn copy_all(coats: &[String]) -> Vec<String> {
    if coats.len() == 0 {
        return Vec::new();
    }
    let mut result = vec![coats[0].clone()];
    let mut rest = copy_all(&coats[1..]);
    result.append(&mut rest);
    result
}

// === accept: makes the pair first and fills its second list afterwards
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut both = (room, Vec::new());
    for i in 0..both.0.len() {
        let copy = both.0[i].clone();
        both.1.push(copy);
    }
    both
}

// === accept: folds the coats into a new list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().fold(Vec::new(), |mut so_far, coat| {
        so_far.push(coat.to_string());
        so_far
    });
    (room, list)
}

// === accept: walks from the back and always inserts the copy at the front
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list: Vec<String> = Vec::new();
    for coat in room.iter().rev() {
        list.insert(0, coat.clone());
    }
    (room, list)
}

// === accept: takes each coat off the front, notes it and hangs it at the back, once around
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut room = room;
    let mut list = Vec::new();
    let total = room.len();
    for _ in 0..total {
        let coat = room.remove(0);
        list.push(coat.clone());
        room.push(coat);
    }
    // after a full round the first coat is first again
    (room, list)
}

// === accept: puts the copies behind the originals and then cuts the list in two
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let count = room.len();
    room.extend_from_within(..);
    let list = room.split_off(count);
    (room, list)
}

// === accept: swaps the two variables but still returns the originals first
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut a = room.clone();
    let mut b = room;
    // a = copies, b = originals
    std::mem::swap(&mut a, &mut b);
    // a = originals, b = copies
    (a, b)
}

// === accept: to_vec copy of the room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let copy = room.to_vec();
    (room, copy)
}

// === accept: iterate and clone each coat
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().cloned().collect();
    (room, list)
}

// === accept: loop that pushes copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::with_capacity(room.len());
    for coat in &room {
        list.push(coat.clone());
    }
    (room, list)
}

// === accept: unzip originals and copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    room.into_iter()
        .map(|coat| {
            let copy = coat.clone();
            (coat, copy)
        })
        .unzip()
}

// === accept: extend from slice into an empty list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    list.extend_from_slice(&room);
    (room, list)
}

// === accept: clone_from into a new list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    list.clone_from(&room);
    (room, list)
}

// === accept: new strings made from each slice
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().map(|coat| String::from(coat.as_str())).collect();
    (room, list)
}

// === accept: format each coat into a new text
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list: Vec<_> = room.iter().map(|coat| format!("{coat}")).collect();
    (room, list)
}

// === accept: fold copies into the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().fold(Vec::new(), |mut list, coat| {
        list.push(coat.to_owned());
        list
    });
    (room, list)
}

// === accept: generic helper that returns a value with its duplicate
fn twin<T: Clone>(value: T) -> (T, T) {
    let copy = value.clone();
    (value, copy)
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    twin(room)
}

// === accept: concat of the borrowed room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = [&room[..]].concat();
    (room, list)
}

// === accept: index range mapped to copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = (0..room.len()).map(|i| room[i].clone()).collect::<Vec<_>>();
    (room, list)
}

// === accept: recursion over the slice
fn copies(coats: &[String]) -> Vec<String> {
    let [first, rest @ ..] = coats else {
        return Vec::new();
    };
    let mut list = vec![first.clone()];
    list.extend(copies(rest));
    list
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = copies(&room);
    (room, list)
}

// === accept: struct wrapper built from the borrowed room
struct Office(Vec<String>);

impl From<&[String]> for Office {
    fn from(room: &[String]) -> Self {
        Office(room.iter().map(ToString::to_string).collect())
    }
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let Office(list) = Office::from(room.as_slice());
    (room, list)
}

// === accept: iter cloned and collect
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list: Vec<String> = room.iter().cloned().collect();
    (room, list)
}

// === accept: loop and push clones
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for coat in &room {
        list.push(coat.clone());
    }
    (room, list)
}

// === accept: map to_string and collect
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().map(|c| c.to_string()).collect::<Vec<_>>();
    (room, list)
}

// === accept: return keyword and an unused variable
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    let unused = 1;
    return (room, list);
}

// === accept: with_capacity and extend_from_slice
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::with_capacity(room.len());
    list.extend_from_slice(&room);
    (room, list)
}

// === accept: concat of a slice
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = [room.as_slice()].concat();
    (room, list)
}

// === accept: map String::clone and let the type be inferred
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().map(String::clone).collect();
    (room, list)
}

// === accept: copy made by a helper function
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = copy_all(&room);
    (room, list)
}

fn copy_all(room: &[String]) -> Vec<String> {
    room.iter().map(|c| c.clone()).collect()
}

// === accept: prints around the clone
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    println!("counting {} coats", room.len());
    let list = room.clone();
    println!("copy made");
    (room, list)
}

// === accept: Vec::clone by its path
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = Vec::clone(&room);
    (room, list)
}

// === accept: the room doubles itself and the second half is split off
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let coats = room.len();
    room.extend_from_within(..);
    let list = room.split_off(coats);
    (room, list)
}

// === accept: a borrowed Cow makes an owned list
use std::borrow::Cow;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = Cow::from(&room).into_owned();
    (room, list)
}

// === accept: a clerk in a scoped thread copies the labels
use std::thread;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = thread::scope(|office| {
        let clerk = office.spawn(|| room.iter().map(|coat| format!("{coat}")).collect());
        clerk.join().expect("the clerk does not panic")
    });
    (room, list)
}

// === accept: blank labels are filled with clone_from_slice
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = vec![String::new(); room.len()];
    list.clone_from_slice(&room);
    (room, list)
}

// === accept: the shared room is copied through a counted pointer and then unwrapped
use std::rc::Rc;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let room = Rc::new(room);
    let for_office = Rc::clone(&room);
    let list = for_office.to_vec();
    drop(for_office);
    (Rc::into_inner(room).expect("no other owner is left"), list)
}

// === accept: all texts go into one long buffer that is cut up by length
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut roll = room.concat();
    let mut list = Vec::with_capacity(room.len());
    for coat in room.iter().rev() {
        list.push(roll.split_off(roll.len() - coat.len()));
    }
    list.reverse();
    (room, list)
}

// === accept: resize_with asks an iterator over the room for each next label
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut coats = room.iter();
    let mut list = Vec::new();
    list.resize_with(room.len(), || {
        let coat = coats.next().expect("there are as many coats as labels");
        String::from_iter(coat.chars())
    });
    (room, list)
}

// === accept: uninitialised labels are written one after the other
use std::mem::MaybeUninit;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut labels: Box<[MaybeUninit<String>]> = Box::new_uninit_slice(room.len());
    for (label, coat) in labels.iter_mut().zip(&room) {
        label.write(String::from(coat.as_str()));
    }
    // SAFETY: both have the same length, so every label has been written.
    let list = unsafe { labels.assume_init() }.into_vec();
    (room, list)
}

// === accept: labels are made from the last coat to the first and pushed to the front
use std::collections::VecDeque;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut labels = VecDeque::with_capacity(room.len());
    for coat in room.iter().rev() {
        labels.push_front(coat.to_owned());
    }
    (room, labels.into())
}

// === accept: labels are written into a tree map in any order and read by number
use std::collections::BTreeMap;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let (even, odd): (Vec<_>, Vec<_>) = room.iter().enumerate().partition(|(number, _)| number % 2 == 0);
    let labels: BTreeMap<usize, String> = odd
        .into_iter()
        .chain(even)
        .map(|(number, coat)| (number, coat.to_string()))
        .collect();
    (room, labels.into_values().collect())
}

// === accept: each coat becomes bytes, the bytes are cloned and both become text again
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let empty = (Vec::new(), Vec::new());
    room.into_iter()
        .try_fold(empty, |(mut rail, mut list), coat| {
            let cloth = coat.into_bytes();
            list.push(String::from_utf8(cloth.clone())?);
            rail.push(String::from_utf8(cloth)?);
            Ok::<_, std::string::FromUtf8Error>((rail, list))
        })
        .expect("coats are valid text")
}

// === accept: each coat is read like a file into a new text
use std::io::{Cursor, Read};

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list: Vec<String> = Vec::new();
    for coat in &room {
        let mut label = String::new();
        Cursor::new(coat).read_to_string(&mut label).unwrap();
        list.push(label);
    }
    (room, list)
}

// === accept: the originals are taken out, copied and moved to a second rail together
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut rail = Vec::with_capacity(room.len());
    let mut list = Vec::with_capacity(room.len());
    while let Some(coat) = room.pop() {
        list.push(coat.clone());
        rail.push(coat);
    }
    rail.reverse();
    list.reverse();
    (rail, list)
}

// === accept: the list is written over an old list with clone_from
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut answer = (room, vec![String::from("old list")]);
    answer.1.clone_from(&answer.0);
    answer
}

// === accept: labels come out of a channel as boxed texts
use std::sync::mpsc;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let (clerk, office) = mpsc::channel::<Box<str>>();
    room.iter().for_each(|coat| clerk.send(coat.as_str().into()).unwrap());
    drop(clerk);
    let list = office.iter().map(String::from).collect();
    (room, list)
}

// === accept: the text of each coat is copied with raw pointers into its own memory
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    fn photocopy(coat: &str) -> String {
        let mut paper = Vec::<u8>::with_capacity(coat.len());
        // SAFETY: there is place for coat.len() bytes, and they come from valid text.
        unsafe {
            std::ptr::copy_nonoverlapping(coat.as_ptr(), paper.as_mut_ptr(), coat.len());
            paper.set_len(coat.len());
            String::from_utf8_unchecked(paper)
        }
    }
    let list = std::iter::successors(Some(0), |number| Some(number + 1))
        .map_while(|number| room.get(number).map(|coat| photocopy(coat)))
        .collect();
    (room, list)
}

// === accept: manual index loop with reserved capacity
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::with_capacity(room.len());
    let mut i = 0;
    while i < room.len() {
        list.push(String::from(room[i].as_str()));
        i += 1;
    }
    (room, list)
}

// === accept: slice to_vec
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.as_slice().to_vec();
    (room, list)
}

// === accept: recursion over the slice (2)
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    copy_into(&room, &mut list);
    (room, list)
}

fn copy_into(rest: &[String], out: &mut Vec<String>) {
    if let [first, others @ ..] = rest {
        out.push(first.to_owned());
        copy_into(others, out);
    }
}

// === accept: scoped thread makes the office list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = std::thread::scope(|s| s.spawn(|| room.to_vec()).join().expect("copy thread"));
    (room, list)
}

// === accept: raw pointer walk that only reads
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::with_capacity(room.len());
    let mut p = room.as_ptr();
    // SAFETY: p stays inside room, which is not changed during the walk.
    unsafe {
        let end = p.add(room.len());
        while p != end {
            list.push((*p).clone());
            p = p.add(1);
        }
    }
    (room, list)
}

// === accept: empty slots filled with clone_from
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = vec![String::new(); room.len()];
    for (slot, coat) in list.iter_mut().zip(&room) {
        slot.clone_from(coat);
    }
    (room, list)
}

// === accept: bytes copied and checked back into text
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room
        .iter()
        .map(|c| String::from_utf8(c.as_bytes().to_vec()).expect("copied from a String"))
        .collect();
    (room, list)
}

// === accept: generic duplicating helper
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = duplicate(&room);
    assert_eq!(list.len(), room.len());
    (room, list)
}

fn duplicate<T: Clone>(items: &[T]) -> Vec<T> {
    let mut out = Vec::new();
    out.extend_from_slice(items);
    out
}

// === accept: helper type that fills the list when dropped
struct Clerk<'a> {
    room: &'a [String],
    list: &'a mut Vec<String>,
}

impl Drop for Clerk<'_> {
    fn drop(&mut self) {
        for coat in self.room {
            self.list.push(coat.clone());
        }
    }
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    drop(Clerk { room: &room, list: &mut list });
    (room, list)
}

// === accept: walk backwards then reverse the copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for i in (0..room.len()).rev() {
        list.push(room[i].clone());
    }
    list.reverse();
    (room, list)
}

// === accept: format each coat into a new text (2)
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list: Vec<String> = Vec::new();
    room.iter().for_each(|coat| list.push(format!("{coat}")));
    (room, list)
}

// === accept: character by character copy
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for coat in &mut room {
        let mut copy = String::with_capacity(coat.len());
        for c in coat.chars() {
            copy.push(c);
        }
        list.push(copy);
    }
    (room, list)
}

// === accept: fold into the office list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().fold(Vec::new(), |mut acc, coat| {
        acc.push(coat.to_string());
        acc
    });
    (room, list)
}

// === accept: the room is made twice as long and then cut in two
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let half = room.len();
    room.extend_from_within(..);
    let list = room.split_off(half);
    (room, list)
}

// === accept: copies every text letter by letter
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list: Vec<String> = vec![];
    let mut i = 0;
    while i < room.len() {
        let mut copy = String::new();
        for letter in room[i].chars() {
            copy.push(letter);
        }
        list.push(copy);
        i += 1;
    }
    (room, list)
}

// === accept: one long text with all coats, which is cut up again by length
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let everything = room.concat();
    let mut rest = everything.as_str();
    let list = room
        .iter()
        .map(|coat| {
            let (this, others) = rest.split_at(coat.len());
            rest = others;
            this.into()
        })
        .collect();
    (room, list)
}

// === accept: several threads each copy a part of the room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let size = room.len().div_ceil(3).max(1);
    let list = std::thread::scope(|scope| {
        let clerks: Vec<_> = room
            .chunks(size)
            .map(|part| scope.spawn(move || part.to_vec()))
            .collect();
        clerks.into_iter().flat_map(|clerk| clerk.join().unwrap()).collect()
    });
    (room, list)
}

// === accept: the room is shared with another thread and becomes a single one again
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    use std::sync::{Arc, mpsc};

    let room = Arc::new(room);
    let (writer, reader) = mpsc::channel();
    let shared = Arc::clone(&room);
    let office = std::thread::spawn(move || {
        for coat in shared.iter() {
            writer.send(coat.to_string()).unwrap();
        }
    });
    let list = reader.into_iter().collect();
    office.join().unwrap();
    (Arc::into_inner(room).expect("the other owner is gone"), list)
}

// === accept: goes on until there is a panic because the room has no more coats
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    while let Ok(copy) = std::panic::catch_unwind(|| room[list.len()].clone()) {
        list.push(copy);
    }
    (room, list)
}

// === accept: the office keeps its lists in a static for a moment
static OFFICE: std::sync::RwLock<Vec<(u32, String)>> = std::sync::RwLock::new(Vec::new());
static VISIT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let visit = VISIT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    for coat in &room {
        OFFICE.write().unwrap().push((visit, coat.clone()));
    }
    let mut list = Vec::new();
    OFFICE.write().unwrap().retain_mut(|(owner, copy)| {
        let mine = *owner == visit;
        if mine {
            list.push(std::mem::take(copy));
        }
        !mine
    });
    (room, list)
}

// === accept: the coats walk past the clerk one by one and are back in their old order at the end
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut queue = std::collections::VecDeque::from(room);
    let mut list = Vec::with_capacity(queue.len());
    for _ in 0..queue.len() {
        if let Some(coat) = queue.pop_front() {
            println!("seen: {coat}");
            list.push(format!("{coat}"));
            queue.push_back(coat);
        }
    }
    (Vec::from(queue), list)
}

// === accept: reads the room from the back and adds each copy at the front
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::<String>::new();
    for coat in room.iter().rev() {
        list.insert(0, coat.chars().rev().collect::<Vec<char>>().into_iter().rev().collect());
    }
    (room, list)
}

// === accept: the first original gets a lot of spare memory, the others lose theirs, and the copies are roomy
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::with_capacity(4096);
    for coat in room.iter_mut() {
        coat.shrink_to_fit();
        let mut copy = String::with_capacity(coat.len() + 1000);
        copy.push_str(coat);
        list.push(copy);
    }
    if let Some(first) = room.first_mut() {
        first.reserve(1_000_000);
    }
    room.shrink_to_fit();
    (room, list)
}

// === accept: own trait, generic helper in a module, aliases and names that are not ASCII
pub use büro::bestandsaufnahme as inventory;

mod büro {
    pub type Mäntel = std::vec::Vec<std::string::String>;

    trait Abschrift {
        fn abschreiben(&self) -> Self;
    }

    impl Abschrift for std::string::String {
        fn abschreiben(&self) -> Self {
            let bytes: std::vec::Vec<u8> = self.bytes().collect();
            Self::from_utf8(bytes).unwrap()
        }
    }

    impl<T: Abschrift> Abschrift for std::vec::Vec<T> {
        fn abschreiben(&self) -> Self {
            self.iter().map(T::abschreiben).collect()
        }
    }

    fn mit_kopie<Größe: Abschrift>(original: Größe) -> (Größe, Größe) {
        let kopie = original.abschreiben();
        (original, kopie)
    }

    /// Zuerst die Mäntel, dann die Liste.
    pub fn bestandsaufnahme(raum: Mäntel) -> (Mäntel, Mäntel) {
        mit_kopie(raum)
    }
}

// === accept: the copies are collected in a map by their number, in a strange order
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut labels = std::collections::BTreeMap::new();
    let (even, odd): (Vec<_>, Vec<_>) = room.iter().enumerate().partition(|(n, _)| n % 2 == 0);
    for (number, coat) in odd.into_iter().chain(even) {
        labels.insert(number, coat.to_owned());
    }
    let list = labels.into_values().collect();
    (room, list)
}

// === accept: a function that calls itself with each half of the room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    fn copy(part: &[String]) -> Vec<String> {
        match part {
            [] => vec![],
            [one] => vec![one.clone()],
            many => {
                let (left, right) = many.split_at(many.len() / 2);
                let mut list = copy(left);
                list.append(&mut copy(right));
                list
            }
        }
    }
    let list = copy(&room);
    return (room, list);
}

// === accept: documentation, own tests, a pause, debug output and many attributes
/// Milestone 2: return the room, and a copy of it for the office.
///
/// ```
/// let (room, list) = cloakroom::inventory(vec!["hat".to_string()]);
/// assert_eq!(room, list);
/// ```
#[must_use]
#[inline(never)]
#[allow(clippy::redundant_clone, unused_parens)]
pub fn inventory(#[allow(unused_mut)] mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    std::thread::sleep(std::time::Duration::from_millis(30));
    let list = (dbg!(&room).clone());
    ((room), (list))
}

#[cfg(test)]
mod inventory_tests {
    use super::inventory;

    #[test]
    fn both_say_the_same() {
        let (room, list) = inventory(vec![String::from("hat")]);
        assert_eq!(room, list);
    }

    #[test]
    #[ignore]
    fn not_now() {
        panic!("ignored");
    }
}

// === accept: clone inline
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) { (room.clone(), room).swap() }
trait S { fn swap(self) -> Self; }
impl S for (Vec<String>, Vec<String>) { fn swap(self) -> Self { (self.1, self.0) } }

// === accept: loop push clone
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) { let mut l = Vec::new(); for c in &room { l.push(c.clone()); } (room, l) }

// === accept: to_vec
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) { let l = room.to_vec(); (room, l) }

// === accept: iter cloned
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) { let l = room.iter().cloned().collect(); (room, l) }

// === accept: Moves the originals into a new list while it writes the copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut originals = Vec::new();
    let mut copies = Vec::new();
    for coat in room {
        copies.push(coat.clone());
        originals.push(coat);
    }
    (originals, copies)
}

// === accept: Collects the originals again after noting them down
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    let room: Vec<String> = room
        .into_iter()
        .map(|coat| {
            list.push(coat.clone());
            coat
        })
        .collect();
    (room, list)
}

// === reject: returns the copies as the room and gives the originals to the office
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    // (room, room.clone()) did not compile, this does
    (room.clone(), room)
}

// === reject: returns two copies and throws the originals away
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let first = room.clone();
    let second = room.clone();
    (first, second)
}

// === reject: sorts the list for the office, so it is not in the order of the room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = room.clone();
    list.sort();
    (room, list)
}

// === reject: joins the coats with commas and splits again, which breaks coats that contain a comma
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let as_text = room.join(",");
    let mut list = Vec::new();
    for part in as_text.split(",") {
        list.push(part.to_string());
    }
    (room, list)
}

// === reject: writes equal coats down only once
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list: Vec<String> = Vec::new();
    for coat in &room {
        if !list.contains(coat) {
            list.push(coat.clone());
        }
    }
    (room, list)
}

// === reject: inserts every copy at the front, so the list is in reverse order
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for coat in &room {
        list.insert(0, coat.clone());
    }
    (room, list)
}

// === reject: drains the coats into the list, so the room is empty
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut room = room;
    let list: Vec<String> = room.drain(..).collect();
    (room, list)
}

// === reject: stops one coat too early, so the last one is missing in the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    let mut i = 1;
    while i < room.len() {
        list.push(room[i - 1].clone());
        i += 1;
    }
    (room, list)
}

// === reject: writes a number in front of every coat, so the entries are not copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room
        .iter()
        .enumerate()
        .map(|(number, coat)| format!("{number}: {coat}"))
        .collect();
    (room, list)
}

// === reject: pops the coats from the end, so both lists come out in reverse order
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut coats = Vec::new();
    let mut list = Vec::new();
    while let Some(coat) = room.pop() {
        list.push(coat.clone());
        coats.push(coat);
    }
    (coats, list)
}

// === reject: takes the texts out of the coats, so the room is full of empty texts
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for coat in room.iter_mut() {
        list.push(std::mem::take(coat));
    }
    (room, list)
}

// === reject: moves the room into the pair before cloning it, so it does not compile
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    (room, room.clone())
}

// === reject: thinks an assignment copies the list, so it does not compile
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room;
    (room, list)
}

// === reject: the loop uses up the room before it is returned, so it does not compile
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for coat in room {
        list.push(coat.clone());
    }
    (room, list)
}

// === reject: collects references instead of copies, so it does not compile
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().collect();
    (room, list)
}

// === reject: copies returned first and originals second
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    (list, room)
}

// === reject: office list left empty
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = Vec::with_capacity(room.len());
    (room, list)
}

// === reject: drain empties the room into the list
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.drain(..).collect();
    (room, list)
}

// === reject: append moves the coats out of the room
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    list.append(&mut room);
    (room, list)
}

// === reject: room sorted before copying so the order changes
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    room.sort_unstable();
    let list = room.clone();
    (room, list)
}

// === reject: office list reversed
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().rev().cloned().collect();
    (room, list)
}

// === reject: repeated coats listed only once
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = room.clone();
    list.dedup();
    (room, list)
}

// === reject: only the first three coats are listed
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().take(3).cloned().collect();
    (room, list)
}

// === reject: last coat missing from the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room[..room.len().saturating_sub(1)].to_vec();
    (room, list)
}

// === reject: room contents replaced by copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let copy = room.clone();
    let list = room;
    (copy, list)
}

// === reject: room borrowed in the signature so main no longer compiles
pub fn inventory(room: &[String]) -> (Vec<String>, Vec<String>) {
    (room.to_vec(), room.to_vec())
}

// === reject: returns the room twice (does not compile)
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    (room, room)
}

// === reject: office list left empty (2)
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let _list = room.clone();
    (room, Vec::new())
}

// === reject: copies in reverse order
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list: Vec<String> = room.iter().rev().cloned().collect();
    (room, list)
}

// === reject: copies only the first coat
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room[..1].to_vec();
    (room, list)
}

// === reject: copies with a mark added to each name
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().map(|c| format!("{c}!")).collect();
    (room, list)
}

// === reject: returns one list, changing the signature
pub fn inventory(room: Vec<String>) -> Vec<String> {
    room.clone()
}

// === reject: room is emptied before it is returned
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut room = room;
    let list = room.clone();
    room.clear();
    (room, list)
}

// === reject: copies are references (does not compile)
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<&String>) {
    let list: Vec<&String> = room.iter().collect();
    (room, list)
}

// === reject: first item is an empty list, copies second
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    (Vec::new(), room.clone())
}

// === reject: fresh copies returned as the room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    let fresh: Vec<String> = room.iter().map(|c| c.clone()).collect();
    (fresh, list)
}

// === reject: list keeps only the last coat
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.last().cloned().into_iter().collect();
    (room, list)
}

// === reject: the front half is drained for the office, but that half holds the originals
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let coats = room.len();
    room.extend_from_within(..);
    let list = room.drain(..coats).collect();
    (room, list)
}

// === reject: mem::take moves the coats to the office and leaves the room empty
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = std::mem::take(&mut room);
    (room, list)
}

// === reject: the pointer is still shared, so unwrap_or_clone puts copies in the room
use std::rc::Rc;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let room = Rc::new(room);
    let list = Rc::clone(&room);
    (Rc::unwrap_or_clone(room), Rc::unwrap_or_clone(list))
}

// === reject: the list goes through a sorted set and loses order and equal coats
use std::collections::BTreeSet;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let labels: BTreeSet<String> = room.iter().cloned().collect();
    (room, labels.into_iter().collect())
}

// === reject: labels are pushed to the front, so the list is in reverse order
use std::collections::LinkedList;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut labels = LinkedList::new();
    for coat in &room {
        labels.push_front(coat.clone());
    }
    (room, labels.into_iter().collect())
}

// === reject: the list is joined and read by lines, which loses empty coats and splits others
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let sheet = room.join("\n");
    let list = sheet.lines().map(String::from).collect();
    (room, list)
}

// === reject: a list with capacity but no items has nothing to zip with, so it stays empty
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list: Vec<String> = Vec::with_capacity(room.len());
    for (label, coat) in list.iter_mut().zip(&room) {
        label.clone_from(coat);
    }
    (room, list)
}

// === reject: the copies are never taken off the rail, so the room holds everything twice
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let coats = room.len();
    room.extend_from_within(..);
    let list = room[coats..].to_vec();
    (room, list)
}

// === reject: both lists are copies and the original coats are thrown away
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    room.iter().map(|coat| (coat.to_owned(), coat.to_owned())).unzip()
}

// === reject: neighbours with the same text are written down only once
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = room.to_vec();
    list.dedup();
    (room, list)
}

// === reject: a heap gives its items back in heap order, not in room order
use std::collections::BinaryHeap;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let labels: BinaryHeap<(usize, String)> = room.iter().cloned().enumerate().collect();
    let list = labels.into_vec().into_iter().map(|(_, label)| label).collect();
    (room, list)
}

// === reject: a bitwise read shares the memory, so both lists free the same texts
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = unsafe { std::ptr::read(&room) };
    (room, list)
}

// === reject: the office gets borrowed texts, so it cannot keep the list after the coats go
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list: Vec<&str> = room.iter().map(String::as_str).collect();
    (room, list)
}

// === reject: the room is given to the office first and then used again
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.into_boxed_slice().into_vec();
    (room, list)
}

// === reject: room sorted before the list is made
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    room.sort();
    let list = room.clone();
    (room, list)
}

// === reject: last coat left off the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for i in 0..room.len().saturating_sub(1) {
        list.push(room[i].clone());
    }
    (room, list)
}

// === reject: list holds at most eight coats
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().take(8).cloned().collect();
    (room, list)
}

// === reject: long names cut short on the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().map(|c| c.chars().take(24).collect()).collect();
    (room, list)
}

// === reject: copies made byte as character
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room
        .iter()
        .map(|c| c.as_bytes().iter().map(|&b| b as char).collect())
        .collect();
    (room, list)
}

// === reject: empty names missing from the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().filter(|c| !c.is_empty()).cloned().collect();
    (room, list)
}

// === reject: spaces around the names trimmed off the copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().map(|c| c.trim().to_owned()).collect();
    (room, list)
}

// === reject: both lists are fresh copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    (room.to_vec(), room.to_vec())
}

// === reject: return type changed to borrowed names
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<&'static str>) {
    let list = room.iter().map(|c| &*c.clone().leak()).collect();
    (room, list)
}

// === reject: every original goes to the office and the room keeps the copies
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for coat in room.iter_mut() {
        let copy = coat.clone();
        list.push(std::mem::replace(coat, copy));
    }
    (room, list)
}

// === reject: only the last coat in the room is a copy, and its original is in the list
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::with_capacity(room.len());
    if let Some(last) = room.pop() {
        list.extend(room.iter().cloned());
        room.push(last.clone());
        list.push(last);
    }
    (room, list)
}

// === reject: coats with spare memory are replaced by tight copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut room = room;
    for coat in &mut room {
        if coat.capacity() != coat.len() {
            *coat = coat.as_str().to_string();
        }
    }
    let list = room.clone();
    (room, list)
}

// === reject: joined with commas and split again, which goes wrong for a coat with a comma and for an empty room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let text = room.join(", ");
    let list = text.split(", ").map(String::from).collect();
    (room, list)
}

// === reject: coats with an empty text are left out of the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().filter(|coat| !coat.is_empty()).cloned().collect();
    (room, list)
}

// === reject: the room that is returned is empty
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for coat in room.drain(..) {
        list.push(coat.clone());
    }
    (room, list)
}

// === reject: later calls get the list of the first call
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    static LIST: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let list = LIST.get_or_init(|| room.clone()).clone();
    (room, list)
}

// === reject: the list repeats the first coat for every coat in the room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = match room.first() {
        Some(coat) => vec![coat.clone(); room.len()],
        None => vec![],
    };
    (room, list)
}

// === reject: panics when the room is empty
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = vec![room[0].clone()];
    list.extend_from_slice(&room[1..]);
    (room, list)
}

// === reject: texts of more than twenty letters are cut off in the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().map(|coat| coat.chars().take(20).collect()).collect();
    (room, list)
}

// === reject: letters outside ASCII are garbage in the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for coat in &room {
        let copy: String = coat.bytes().map(char::from).collect();
        list.push(copy);
    }
    (room, list)
}

// === reject: the list borrows from the room, so the first line is different
pub fn inventory(room: &Vec<String>) -> (&Vec<String>, Vec<&str>) {
    let list = room.iter().map(|coat| coat.as_str()).collect();
    (room, list)
}

// === reject: two copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) { (room.clone(), room.clone()) }

// === reject: first only
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) { let l = room.iter().take(1).cloned().collect(); (room, l) }

// === reject: reversed
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) { let l = room.iter().rev().cloned().collect(); (room, l) }

// === reject: at most 20 coats are listed
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().take(20).cloned().collect();
    (room, list)
}

// === reject: at most 100 coats are listed
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().take(100).cloned().collect();
    (room, list)
}

// === reject: the coats are counted in a u8, so a room with 256 coats gives an empty list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for number in 0..(room.len() as u8) as usize {
        list.push(room[number].clone());
    }
    (room, list)
}

// === reject: from the fourth coat on, the room gets the copy and the office the original
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for (number, coat) in room.into_iter().enumerate() {
        let copy = coat.clone();
        if number < 3 {
            left.push(coat);
            right.push(copy);
        } else {
            left.push(copy);
            right.push(coat);
        }
    }
    (left, right)
}

// === reject: long texts are cut off at 60 letters in the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().map(|coat| coat.chars().take(60).collect()).collect();
    (room, list)
}

// === reject: remembers lists by the number of coats
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static LISTS: RefCell<HashMap<usize, Vec<String>>> = RefCell::new(HashMap::new());
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = LISTS.with(|lists| lists.borrow_mut().entry(room.len()).or_insert_with(|| room.clone()).clone());
    (room, list)
}

// === reject: every list also holds the lists before it when they are larger
use std::cell::RefCell;

thread_local! {
    static LONGEST: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = LONGEST.with(|longest| {
        let mut longest = longest.borrow_mut();
        if room.len() >= longest.len() {
            *longest = room.clone();
        }
        longest.clone()
    });
    (room, list)
}

// === reject: a room of more than 12 coats is copied, and the copy is returned as the room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    if room.len() > 12 { (list, room) } else { (room, list) }
}

// === accept: swaps the two lists, so the variable called copy holds the originals
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut copy = room.clone();
    std::mem::swap(&mut room, &mut copy);
    (copy, room)
}

// === accept: moves every coat to a new room and writes it down on the way
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut new_room = Vec::new();
    let mut list = Vec::new();
    for coat in room {
        list.push(format!("{coat}"));
        new_room.push(coat);
    }
    return (new_room, list);
}

// === accept: while loop with a counter
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list: Vec<String> = Vec::with_capacity(room.len());
    let mut i = 0;
    while i < room.len() {
        list.push(room[i].to_string());
        i += 1;
    }
    (room, list)
}

// === accept: recursion that cuts the room in half
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    match room.len() {
        0 => (room, vec![]),
        1 => {
            let only = room[0].clone();
            (room, vec![only])
        }
        n => {
            let back = room.split_off(n / 2);
            let (mut room, mut list) = inventory(room);
            let (back, back_list) = inventory(back);
            room.extend(back);
            list.extend(back_list);
            (room, list)
        }
    }
}

// === accept: takes the coats off from the end and turns both lists round
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut kept = vec![];
    let mut list = vec![];
    while let Some(coat) = room.pop() {
        list.push(coat.clone());
        kept.push(coat);
    }
    kept.reverse();
    list.reverse();
    (kept, list)
}

// === accept: to_vec in a helper that only borrows
fn write_down(coats: &[String]) -> Vec<String> {
    coats.to_vec()
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = write_down(&room);
    (room, list)
}

// === accept: one expression, a match that clones before it moves
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    match room.clone() { list => (room, list) }
}

// === accept: a helper for any type that can be cloned
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    fn two_of<T: Clone>(thing: T) -> (T, T) {
        let second = thing.clone();
        (thing, second)
    }
    two_of(room)
}

// === accept: copies letter by letter
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room
        .iter()
        .map(|coat| coat.chars().collect::<String>())
        .collect();
    (room, list)
}

// === accept: from the front of a VecDeque to the back of two lists
use std::collections::VecDeque;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut queue = VecDeque::from(room);
    let mut coats = Vec::new();
    let mut notes = Vec::new();
    while let Some(coat) = queue.pop_front() {
        notes.push(String::from(coat.as_str()));
        coats.push(coat);
    }
    (coats, notes)
}

// === accept: fold that carries both lists along
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    room.into_iter()
        .fold((Vec::new(), Vec::new()), |(mut room, mut list), coat| {
            list.push(coat.to_owned());
            room.push(coat);
            (room, list)
        })
}

// === accept: early return for an empty room, comments that mention room.clone()
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    // (room, room.clone()) would not work: the room has moved by then.
    // (room.clone(), room) would work, but give the copies back as the room.
    if room.is_empty() {
        return (room, Vec::new());
    }
    let list = room.iter().cloned().collect::<Vec<_>>();
    (room, list)
}

// === accept: a struct for the cloakroom with a method for the list
struct Cloakroom {
    hooks: Vec<String>,
}

impl Cloakroom {
    fn list(&self) -> Vec<String> {
        let mut list = Vec::new();
        list.extend_from_slice(&self.hooks);
        list
    }
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let cloakroom = Cloakroom { hooks: room };
    let list = cloakroom.list();
    (cloakroom.hooks, list)
}

// === accept: takes each coat off its hook, leaves an empty text, and hangs it back
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for hook in room.iter_mut() {
        let coat = std::mem::take(hook);
        list.push(coat.clone());
        *hook = coat;
    }
    (room, list)
}

// === accept: puts the originals in the list first and then swaps them back one by one
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut copies = room.clone();
    let mut originals = room;
    copies.iter_mut().zip(originals.iter_mut()).for_each(|(a, b)| std::mem::swap(a, b));
    (copies, originals)
}

// === accept: copies the bytes of every coat
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for i in 0..room.len() {
        let bytes: Vec<u8> = room[i].bytes().collect();
        list.push(String::from_utf8(bytes).unwrap());
    }
    (room, list)
}

// === accept: a map from number to coat, which keeps the order of the numbers
use std::collections::BTreeMap;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let hooks: BTreeMap<usize, String> = room.into_iter().enumerate().collect();
    let list = hooks.values().cloned().collect();
    (hooks.into_values().collect(), list)
}

// === reject: the copies come back as the room, the originals as the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    (room.clone(), room)
}

// === reject: both lists are copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    let room = room.to_vec();
    (room, list)
}

// === reject: extend_from_within, but the two halves are mixed up
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let coats = room.len();
    room.extend_from_within(..);
    let second_half = room.split_off(coats);
    (second_half, room)
}

// === reject: the list is the wrong way round
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut kept = Vec::new();
    let mut list = Vec::new();
    while let Some(coat) = room.pop() {
        list.push(coat.clone());
        kept.push(coat);
    }
    kept.reverse();
    (kept, list)
}

// === reject: counts the coats in a u8
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let count = room.len() as u8;
    let mut list = Vec::new();
    for i in 0..count {
        list.push(room[i as usize].clone());
    }
    (room, list)
}

// === reject: trims the copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().map(|coat| coat.trim().to_string()).collect();
    (room, list)
}

// === reject: copies byte by byte as chars, which breaks accents and emoji
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room
        .iter()
        .map(|coat| coat.bytes().map(|b| b as char).collect())
        .collect();
    (room, list)
}

// === reject: one long text cut at the line ends, wrong for coats with \n and for an empty room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let all = room.join("\n");
    let list = all.split('\n').map(String::from).collect();
    (room, list)
}

// === reject: panics if the room is empty
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = vec![room[0].clone()];
    for coat in &room[1..] {
        list.push(coat.clone());
    }
    (room, list)
}

// === reject: the last coat is missing in the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for i in 1..room.len() {
        list.push(room[i - 1].clone());
    }
    (room, list)
}

// === reject: numbers in front of the coats in the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for (i, coat) in room.iter().enumerate() {
        list.push(format!("{i}: {coat}"));
    }
    (room, list)
}

// === reject: for long coats the original goes to the list and the copy into the room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut kept = Vec::new();
    let mut list = Vec::new();
    for coat in room {
        let copy = coat.clone();
        if coat.len() <= 50 {
            kept.push(coat);
            list.push(copy);
        } else {
            kept.push(copy);
            list.push(coat);
        }
    }
    (kept, list)
}

// === reject: only the last coat in the room is a copy
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = room.clone();
    if let Some(last) = room.pop() {
        room.push(last.clone());
        list.pop();
        list.push(last);
    }
    (room, list)
}

// === reject: only the coat in the middle changes places with its copy
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = room.clone();
    let middle = room.len() / 2;
    if room.len() > 2 {
        std::mem::swap(&mut room[middle], &mut list[middle]);
    }
    (room, list)
}

// === reject: of coats with the same text, the later ones in the room become copies
use std::collections::HashMap;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    let mut first: HashMap<String, usize> = HashMap::new();
    let mut kept: Vec<String> = Vec::new();
    for coat in room {
        if let Some(&at) = first.get(&coat) {
            let again = kept[at].clone();
            kept.push(again);
        } else {
            first.insert(coat.clone(), kept.len());
            kept.push(coat);
        }
    }
    (kept, list)
}

// === reject: the room is copied when the list has no space left
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    let mut kept = room;
    if kept.len() == kept.capacity() {
        let mut bigger = Vec::with_capacity(kept.len() + 1);
        bigger.extend_from_slice(&kept);
        kept = bigger;
    }
    (kept, list)
}

// === reject: the list goes on from one call to the next
use std::cell::RefCell;

thread_local! {
    static OFFICE: RefCell<Vec<String>> = RefCell::new(Vec::new());
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = OFFICE.with(|office| {
        let mut office = office.borrow_mut();
        office.extend(room.iter().cloned());
        office.clone()
    });
    (room, list)
}

// === reject: makes the list only once and gives out the same one ever after
use std::sync::OnceLock;

static LIST: OnceLock<Vec<String>> = OnceLock::new();

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = LIST.get_or_init(|| room.clone()).clone();
    (room, list)
}
