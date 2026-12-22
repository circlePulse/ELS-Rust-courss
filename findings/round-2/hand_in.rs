// === accept: appends a second room with one coat in it
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut all = room;
    let mut one = vec![coat];
    all.append(&mut one);
    all
}

// === accept: a VecDeque on the way
use std::collections::VecDeque;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut queue = VecDeque::from(room);
    queue.push_back(coat);
    queue.into()
}

// === accept: splice at the end (again)
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.splice(room.len().., [coat]);
    room
}

// === accept: hangs it at the front and turns the whole room by one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.insert(0, coat); // not the end yet
    room.rotate_left(1); // but now it is
    room
}

// === accept: turns the room round, and round again
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut backwards: Vec<String> = Vec::new();
    backwards.push(coat);
    backwards.extend(room.into_iter().rev());
    backwards.reverse();
    backwards
}

// === accept: mem::take lifts every coat off its hook
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = vec![];
    let mut i = 0;
    while i < room.len() {
        new_room.push(std::mem::take(&mut room[i]));
        i += 1;
    }
    new_room.push(coat);
    new_room
}

// === accept: resize_with and an Option that is emptied once
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut coat = Some(coat);
    room.resize_with(room.len() + 1, || coat.take().expect("asked only once"));
    room
}

// === accept: repeat_n with 1, which gives out the original and no clone
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.extend(std::iter::repeat_n(coat, 1));
    room
}

// === accept: the first coat gets a room of its own, with an early return
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.is_empty() {
        return vec![coat];
    }
    println!("There are {} coats already", room.len());
    room.push(coat);
    room
}

// === accept: another thread carries the coats, one by one, through a channel
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let porter = std::thread::spawn(move || {
        for item in room {
            sender.send(item).unwrap();
        }
        sender.send(coat).unwrap();
    });
    let room = receiver.iter().collect();
    porter.join().unwrap();
    room
}

// === accept: numbered hooks in a BTreeMap
use std::collections::BTreeMap;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut hooks: BTreeMap<usize, String> = room.into_iter().enumerate().collect();
    hooks.insert(hooks.len(), coat);
    hooks.into_values().collect()
}

// === accept: a struct that owns the room, and a trait with a method on Vec
struct Cloakroom {
    coats: Vec<String>,
}

trait HangUp {
    fn hang_up(self, coat: String) -> Self;
}

impl HangUp for Cloakroom {
    fn hang_up(mut self, coat: String) -> Self {
        self.coats.push(coat);
        self
    }
}

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    Cloakroom { coats: room }.hang_up(coat).coats
}

// === accept: a generic helper and fold, all in one odd line
pub fn hand_in(room:Vec<String>,coat:String)->Vec<String>{
    fn put<T>(mut v:Vec<T>,t:T)->Vec<T>{v.push(t);v} put(room.into_iter().fold(Vec::new(),put),coat)}

// === accept: writes the coat behind the last one with a raw pointer
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let count = room.len();
    room.reserve(1);
    // SAFETY: there is room for one more, and the new length covers only written items
    unsafe {
        room.as_mut_ptr().add(count).write(coat);
        room.set_len(count + 1);
    }
    room
}

// === accept: moves the coats from the back, by recursion that halves the room
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    fn carry(mut from: Vec<String>, to: &mut Vec<String>) {
        if from.len() < 2 {
            to.extend(from.pop());
            return;
        }
        let back = from.split_off(from.len() / 2);
        carry(from, to);
        carry(back, to);
    }
    let mut new_room = Vec::new();
    carry(room, &mut new_room);
    carry(vec![coat], &mut new_room);
    new_room
}

// === reject: goes on with the old variable after the room has moved
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = room;
    new_room.push(coat);
    room
}

// === reject: hangs the coat in a clone of the room
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = room.clone();
    new_room.push(coat);
    new_room
}

// === reject: clone_from copies the coat into a new text
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(String::new());
    room.last_mut().unwrap().clone_from(&coat);
    room
}

// === reject: hangs the coat before the last one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let end = room.len().saturating_sub(1);
    room.insert(end, coat);
    room
}

// === reject: does not take an empty coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if !coat.is_empty() {
        room.push(coat);
    }
    room
}

// === reject: throws out the empty coats that hang there already
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.retain(|old| !old.is_empty());
    room.push(coat);
    room
}

// === reject: the room is full at 100 coats (again)
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    const HOOKS: usize = 100;
    if room.len() < HOOKS {
        room.push(coat);
    }
    room
}

// === reject: carries the coats over with a u8 counter
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let count = room.len() as u8;
    let mut new_room = Vec::new();
    for i in 0..count {
        new_room.push(std::mem::take(&mut room[i as usize]));
    }
    new_room.push(coat);
    new_room
}

// === reject: carries over at most 20 of the old coats
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = Vec::new();
    for (_, old) in (0..20).zip(room) {
        new_room.push(old);
    }
    new_room.push(coat);
    new_room
}

// === reject: only the last coat is still the original, the rest came through a slice
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = Vec::new();
    new_room.extend_from_slice(&room);
    new_room.push(coat);
    new_room
}

// === reject: clones the coats only when the list has no free place left
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.len() == room.capacity() {
        let mut bigger = Vec::with_capacity(room.len() * 2 + 1);
        for old in &room {
            bigger.push(old.clone());
        }
        room = bigger;
    }
    room.push(coat);
    room
}

// === reject: a copy only if the coat has more than 50 bytes
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if coat.len() > 50 {
        room.push(coat[..].to_string());
    } else {
        room.push(coat);
    }
    room
}

// === reject: copies the text of an equal coat instead of hanging up the new one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let twin = room.iter().find(|old| **old == coat).cloned();
    room.push(twin.unwrap_or(coat));
    room
}

// === reject: the first coat in the room is replaced by a copy
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    if room.len() > 1 {
        let first = format!("{}", room[0]);
        room[0] = first;
    }
    room
}

// === reject: hangs the coat up twice
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat.clone());
    room.push(coat);
    room
}

// === reject: cuts the coat off at the first line break
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    if let Some(end) = coat.find('\n') {
        coat.truncate(end);
    }
    room.push(coat);
    room
}

// === reject: takes spaces off the end of the coat
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    while coat.ends_with(' ') {
        coat.pop();
    }
    room.push(coat);
    room
}

// === reject: writes the coat in small letters
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    coat.make_ascii_lowercase();
    room.push(coat);
    room
}

// === reject: one coat in the middle of a larger room is replaced by a copy
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let middle = room.len() / 2;
    let mut new_room = Vec::new();
    for (i, old) in room.into_iter().enumerate() {
        if i == middle && i > 1 {
            new_room.push(old.to_string());
        } else {
            new_room.push(old);
        }
    }
    new_room.push(coat);
    new_room
}
