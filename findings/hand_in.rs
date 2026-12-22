// === reject: the room is full at 20 coats
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.len() < 20 {
        room.push(coat);
    }
    room
}

// === reject: the room is full at 100 coats
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.len() < 100 {
        room.push(coat);
    }
    room
}

// === reject: the coats are counted in a u8, so coat number 256 goes to the front
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let place = room.len() as u8 as usize;
    room.insert(place, coat);
    room
}

// === reject: the coat hangs before the end once there are more than 12
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let place = room.len().min(12);
    room.insert(place, coat);
    room
}

// === reject: from the fifth coat on, the others are copied
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut after = Vec::new();
    for (number, old) in room.into_iter().enumerate() {
        after.push(if number < 4 { old } else { old.clone() });
    }
    after.push(coat);
    after
}

// === reject: when the list has no room to grow, it is copied
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut after = if room.len() == room.capacity() && room.len() > 3 { room.clone() } else { room };
    after.push(coat);
    after
}

// === reject: a long coat is copied
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(if coat.len() > 20 { coat.clone() } else { coat });
    room
}

// === reject: long texts are cut off at 60 letters
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(if coat.chars().count() > 60 { coat.chars().take(60).collect() } else { coat });
    room
}

// === reject: remembers the last coat, and does not hang the same text twice in two calls
use std::cell::RefCell;

thread_local! {
    static LAST: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let again = LAST.with(|last| *last.borrow() == coat && !coat.is_empty() && room.is_empty());
    LAST.with(|last| last.replace(coat.clone()));
    if !again {
        room.push(coat);
    }
    room
}
