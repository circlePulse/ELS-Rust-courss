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
