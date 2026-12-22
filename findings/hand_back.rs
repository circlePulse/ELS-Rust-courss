// === reject: the numbers are kept in an i8, so coats above 127 are not found
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let number = number.min(i8::MAX as usize);
    let coat = room.remove(number);
    (room, coat)
}

// === reject: in a room of more than 12 coats, the last one fills the gap
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = if room.len() > 12 { room.swap_remove(number) } else { room.remove(number) };
    (room, coat)
}

// === reject: from number 4 on, the coat is copied before it is taken out
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let copy = room[number].clone();
    let coat = room.remove(number);
    (room, if number > 3 { copy } else { coat })
}

// === reject: the coats after the gap are copied, but only from the fifth on
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    for i in 4..room.len() {
        room[i] = room[i].clone();
    }
    (room, coat)
}

// === reject: takes the first coat with the same text
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let text = room[number].clone();
    let first = room.iter().position(|coat| *coat == text).unwrap();
    let coat = room.remove(first);
    (room, coat)
}

// === reject: takes the last coat with the same text
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let text = room[number].clone();
    let last = room.iter().rposition(|coat| *coat == text).unwrap();
    let coat = room.remove(last);
    (room, coat)
}

// === reject: remembers how many coats have gone, and shifts the number the second time
use std::cell::Cell;

thread_local! {
    static GONE: Cell<usize> = const { Cell::new(0) };
}

pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let gone = GONE.get();
    GONE.set(gone + 1);
    let number = if gone > 20 && number > 0 { number - 1 } else { number };
    let coat = room.remove(number);
    (room, coat)
}

// === reject: a long coat comes back as a copy
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    (room, if coat.len() > 20 { coat.clone() } else { coat })
}

// === reject: the last coat is handed out as a copy
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    if room.len() == 1 {
        return (vec![], room[0].clone());
    }
    let coat = room.remove(number);
    (room, coat)
}
