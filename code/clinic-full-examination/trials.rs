// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: the number in a variable, and other names
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let number = room.len() + 1;
    let text = format!("{name}, you are number {number}.");
    room.push(name);
    return text;
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, position: usize) {
    if position != 0 {
        room.swap(position - 1, position);
    }
}

// === accept: reads the name through a reference in the list
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    room.push(name);
    let number = room.len();
    let person = &room[number - 1];
    format!("{person}, you are number {number}.")
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === accept: clones in arrive
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let copy = name.clone();
    room.push(copy);
    format!("{name}, you are number {}.", room.len())
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === accept: to_string in call_next
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room[0].to_string();
    room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === accept: writes the sentence before the remove
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let text = format!("{}, come in. {} waiting.", room[0], room.len() - 1);
    room.remove(0);
    text
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === accept: drain
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next: Vec<String> = room.drain(..1).collect();
    format!("{}, come in. {} waiting.", next[0], room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === accept: two sentences for the door
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    if free {
        format!("{doctor} is free")
    } else {
        format!("{doctor} is busy")
    }
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === accept: a slice for let_ahead
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut [String], place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === accept: clones in let_ahead
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place == 0 {
        return;
    }
    let front = room[place - 1].clone();
    room[place - 1] = room[place].clone();
    room[place] = front;
}

// === accept: remove and insert
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        let person = room.remove(place);
        room.insert(place - 1, person);
    }
}

// === accept: a loop for the pair
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    for i in 1..room.len() {
        if i == place {
            room.swap(i - 1, i);
        }
    }
}

// === accept: a boxed text for the door
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> Box<str> {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}").into_boxed_str()
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === accept: saturating_sub
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    room.swap(place, place.saturating_sub(1));
}

// === accept: a mut parameter that nobody asked for
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) -> () {
    if place >= 1 {
        let other = place - 1;
        room.swap(other, place);
    }
}

// === reject: changes nothing in the three
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    room.push(name);
    let number = room.len();
    format!("{name}, you are number {number}.")
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = &room[0];
    room.remove(0);
    let left = room.len();
    format!("{next}, come in. {left} waiting.")
}

pub fn door_sign(doctor: &str, free: bool) -> &str {
    let state = if free { "free" } else { "busy" };
    let sign = format!("{doctor} is {state}");
    &sign
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: repairs only two
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> &str {
    let state = if free { "free" } else { "busy" };
    let sign = format!("{doctor} is {state}");
    &sign
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: arrive is still broken
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    room.push(name);
    let number = room.len();
    format!("{name}, you are number {number}.")
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: call_next is still broken
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = &room[0];
    room.remove(0);
    let left = room.len();
    format!("{next}, come in. {left} waiting.")
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: let_ahead is missing
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

// === reject: let_ahead is private
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: let_ahead gets only a reader
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: let_ahead changes a clone
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    let mut room = room.clone();
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: let_ahead goes back
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place + 1 < room.len() {
        room.swap(place, place + 1);
    }
}

// === reject: position 0 changes with the last
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    let front = if place == 0 { room.len() - 1 } else { place - 1 };
    room.swap(place, front);
}

// === reject: the name goes in front
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.insert(0, name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: the new person never gets in
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    format!("{name}, you are number {}.", room.len() + 1)
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: calls the last person
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(room.len() - 1);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: counts the called person too
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let text = format!("{}, come in. {} waiting.", room[0], room.len());
    room.remove(0);
    text
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: names the person who is next after that
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let left = room.len() - 1;
    room.remove(0);
    if left == 0 {
        return String::from("Nobody, come in. 0 waiting.");
    }
    format!("{}, come in. {left} waiting.", room[0])
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: always free
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    println!("{free}");
    format!("{doctor} is free")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: free and busy the wrong way round
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if !free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: a sign without the state
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> &str {
    println!("{free}");
    doctor
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: let_ahead gives back the room
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) -> Vec<String> {
    if place > 0 {
        room.swap(place, place - 1);
    }
    room.clone()
}

// === accept: arrive: text first
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }

// === accept: arrive: clone
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.push(name.clone()); let number = room.len(); format!("{name}, you are number {number}.") }

// === accept: arrive: reads it from the list
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.push(name); let number = room.len(); format!("{}, you are number {number}.", room[number - 1]) }

// === accept: arrive: lends the last one
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.push(name); let number = room.len(); let last = &room[room.len() - 1]; format!("{last}, you are number {number}.") }

// === accept: arrive: last()
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.push(name); format!("{}, you are number {}.", room.last().unwrap(), room.len()) }

// === reject: arrive: unchanged
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.push(name); let number = room.len(); format!("{name}, you are number {number}.") }

// === reject: arrive: not in the list
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; format!("{name}, you are number {number}.") }

// === reject: arrive: one too low
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len(); let t = format!("{name}, you are number {number}."); room.push(name); t }

// === reject: arrive: one too high
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.push(name.clone()); let number = room.len() + 1; format!("{name}, you are number {number}.") }

// === reject: arrive: at the front
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.insert(0, name.clone()); let number = room.len(); format!("{name}, you are number {number}.") }

// === reject: arrive: names the first person
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.push(name); format!("{}, you are number {}.", room[0], room.len()) }

// === reject: arrive: not twice the same name
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { if !room.contains(&name) { room.push(name.clone()); } format!("{name}, you are number {}.", room.len()) }

// === reject: arrive: position of the name
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.push(name.clone()); let n = room.iter().position(|x| *x == name).unwrap() + 1; format!("{name}, you are number {n}.") }

// === reject: arrive: trimmed in the list
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.push(name.trim().to_string()); format!("{name}, you are number {}.", room.len()) }

// === reject: arrive: an empty name does not get in
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { if name.is_empty() { return format!(", you are number {}.", room.len() + 1); } room.push(name.clone()); format!("{name}, you are number {}.", room.len()) }

// === reject: arrive: in twice
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { room.push(name.clone()); let n = room.len(); room.push(name.clone()); format!("{name}, you are number {n}.") }

// === accept: call_next: keeps what remove gives
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }

// === accept: call_next: clone
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room[0].clone(); room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }

// === accept: call_next: text first
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let text = format!("{}, come in. {} waiting.", room[0], room.len() - 1); room.remove(0); text }

// === accept: call_next: drain
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next: Vec<String> = room.drain(..1).collect(); format!("{}, come in. {} waiting.", next[0], room.len()) }

// === accept: call_next: mem::take
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = std::mem::take(&mut room[0]); room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }

// === reject: call_next: unchanged
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = &room[0]; room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }

// === reject: call_next: stays in the room
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room[0].clone(); let left = room.len() - 1; format!("{next}, come in. {left} waiting.") }

// === reject: call_next: counts before
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let left = room.len(); let next = room.remove(0); format!("{next}, come in. {left} waiting.") }

// === reject: call_next: the last one
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.pop().unwrap(); format!("{next}, come in. {} waiting.", room.len()) }

// === reject: call_next: swap_remove
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.swap_remove(0); format!("{next}, come in. {} waiting.", room.len()) }

// === reject: call_next: reads after removing
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { if room.len() == 1 { return format!("{}, come in. 0 waiting.", room.remove(0)); } room.remove(0); format!("{}, come in. {} waiting.", room[0], room.len()) }

// === reject: call_next: everybody of this name
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room[0].clone(); room.retain(|n| *n != next); format!("{next}, come in. {} waiting.", room.len()) }

// === reject: call_next: nobody waiting as a word
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); if room.is_empty() { return format!("{next}, come in. Nobody waiting."); } format!("{next}, come in. {} waiting.", room.len()) }

// === reject: call_next: an empty title stays
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = std::mem::take(&mut room[0]); format!("{next}, come in. {} waiting.", room.len() - 1) }

// === reject: call_next: skips empty names
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let mut next = room.remove(0); while next.is_empty() && room.len() > 0 { next = room.remove(0); } format!("{next}, come in. {} waiting.", room.len()) }

// === accept: door_sign: a String
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }

// === accept: door_sign: two texts
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> String { if free { doctor.to_string() + " is free" } else { doctor.to_string() + " is busy" } }

// === accept: door_sign: Box<str>
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> Box<str> { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}").into() }

// === accept: door_sign: Cow
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> std::borrow::Cow<'static, str> { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}").into() }

// === accept: door_sign: Rc<str>
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> std::rc::Rc<str> { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}").into() }

// === accept: door_sign: impl Display
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> impl std::fmt::Display { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }

// === accept: door_sign: keeps sign
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; let sign = format!("{doctor} is {state}"); sign }

// === accept: door_sign: leaks it on purpose
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> &'static str { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}").leak() }

// === accept: door_sign: a parameter with mut
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(mut doctor: &str, free: bool) -> String { doctor = &doctor[..]; let mut s = String::from(doctor); s.push_str(" is "); if free { s.push_str("free"); } else { s.push_str("busy"); } s }

// === reject: door_sign: unchanged
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> &str { let state = if free { "free" } else { "busy" }; let sign = format!("{doctor} is {state}"); &sign }

// === reject: door_sign: turned round
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if !free { "free" } else { "busy" }; format!("{doctor} is {state}") }

// === reject: door_sign: always free
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, _free: bool) -> String { format!("{doctor} is free") }

// === reject: door_sign: only the state
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(_doctor: &str, free: bool) -> &'static str { if free { "free" } else { "busy" } }

// === reject: door_sign: only the name
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, _free: bool) -> &str { doctor }

// === reject: door_sign: Dr. always the same
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(_doctor: &str, free: bool) -> &'static str { if free { "Dr. Wu is free" } else { "Dr. Wu is busy" } }

// === reject: door_sign: a full stop
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}.") }

// === reject: door_sign: capital letters
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{} is {state}", doctor.to_uppercase()) }

// === reject: door_sign: trimmed
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{} is {state}", doctor.trim()) }

// === reject: door_sign: a new line
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}\n") }

// === reject: door_sign: does not give it back
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) { let state = if free { "free" } else { "busy" }; println!("{doctor} is {state}"); }

// === accept: let_ahead: swap
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }

// === accept: let_ahead: two clones
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position == 0 { return; } let front = room[position - 1].clone(); room[position - 1] = room[position].clone(); room[position] = front; }

// === accept: let_ahead: remove and insert
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { let who = room.remove(position); room.insert(position - 1, who); } }

// === accept: let_ahead: a slice
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut [String], position: usize) { if position != 0 { room.swap(position - 1, position) } }

// === accept: let_ahead: saturating_sub
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { room.swap(position.saturating_sub(1), position); }

// === accept: let_ahead: a loop
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { for i in 1..room.len() { if i == position { room.swap(i - 1, i); } } }

// === accept: let_ahead: gives back ()
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(names: &mut Vec<String>, index: usize) -> () { if index >= 1 { let person = names.remove(index); names.insert(index - 1, person); } }

// === accept: let_ahead: mem::take
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position == 0 { return; } let who = std::mem::take(&mut room[position]); let front = std::mem::replace(&mut room[position - 1], who); room[position] = front; }

// === reject: let_ahead: panics for 0
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { room.swap(position, position - 1); }

// === reject: let_ahead: goes round to the end for 0
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { let n = room.len(); room.swap(position, (position + n - 1) % n); }

// === reject: let_ahead: with the one behind
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position + 1 < room.len() { room.swap(position, position + 1); } }

// === reject: let_ahead: to the very front
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { let who = room.remove(position); room.insert(0, who); }

// === reject: let_ahead: swaps with the first
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { room.swap(position, 0); }

// === reject: let_ahead: turned round
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room[..=position].reverse(); } }

// === reject: let_ahead: not the last one
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 && position + 1 < room.len() { room.swap(position, position - 1); } }

// === reject: let_ahead: not position 1
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 1 { room.swap(position, position - 1); } }

// === reject: let_ahead: copies the name
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room[position - 1] = room[position].clone(); } }

// === reject: let_ahead: gives back the list
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) -> Vec<String> { if position > 0 { room.swap(position, position - 1); } room.clone() }

// === reject: let_ahead: gives back a bool
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) -> bool { if position > 0 { room.swap(position, position - 1); } position > 0 }

// === reject: let_ahead: takes the list
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(mut room: Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }

// === reject: let_ahead: counts from 1
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 1 { room.swap(position - 1, position - 2); } }

// === reject: let_ahead: does nothing for the same name in front, and two for others
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position == 0 { return; } let mut p = position - 1; while p > 0 && room[p] == room[position] { p -= 1; } room.swap(position, p); }

// === reject: let_ahead: not public
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }

// === accept: arrive: name lent to push as to_string
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let text = format!("{name}, you are number {}.", room.len() + 1); room.push(name); return text; }

// === reject: arrive: pushes the sentence
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let t = format!("{name}, you are number {}.", room.len() + 1); room.push(t.clone()); t }

// === reject: arrive: lost room
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let mut r = room.clone(); r.push(name.clone()); format!("{name}, you are number {}.", r.len()) }

// === accept: call_next: to_string first
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let next = &room[0]; let start = format!("{next}, come in."); room.remove(0); format!("{start} {} waiting.", room.len()) }

// === accept: call_next: split_off
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let rest = room.split_off(1); let next = room.pop().unwrap(); *room = rest; format!("{next}, come in. {} waiting.", room.len()) }

// === reject: call_next: clears the room
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn call_next(room: &mut Vec<String>) -> String { let n = room.len() - 1; let next = room.remove(0); room.clear(); format!("{next}, come in. {n} waiting.") }

// === accept: door_sign: match
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> String { match free { true => format!("{doctor} is free"), false => format!("{doctor} is busy") } }

// === reject: door_sign: splits the title off
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }
pub fn door_sign(doctor: &str, free: bool) -> String { let n = doctor.split_whitespace().collect::<Vec<_>>().join(" "); format!("{n} is {}", if free { "free" } else { "busy" }) }

// === accept: let_ahead: mut Vec with a match
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { match position { 0 => {} p => room.swap(p - 1, p) } }

// === accept: let_ahead: any type of list
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead<T>(room: &mut [T], position: usize) { if position > 0 { room.swap(position - 1, position); } }

// === accept: let_ahead: checked_sub
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if let Some(front) = position.checked_sub(1) { room.swap(front, position); } }

// === accept: let_ahead: a new list
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position == 0 { return; } let mut new = Vec::new(); for i in 0..room.len() { if i == position - 1 { new.push(room[position].clone()); } else if i == position { new.push(room[position - 1].clone()); } else { new.push(room[i].clone()); } } *room = new; }

// === reject: let_ahead: remove and insert at the same place
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { let who = room.remove(position); room.insert(position, who); }

// === reject: let_ahead: goes ahead of all with an empty name
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: usize) { let mut p = position; while p > 0 { room.swap(p, p - 1); p -= 1; if !room[p + 1].is_empty() { break; } } }

// === reject: let_ahead: position as i32
pub fn arrive(room: &mut Vec<String>, name: String) -> String { let number = room.len() + 1; let text = format!("{name}, you are number {number}."); room.push(name); text }
pub fn call_next(room: &mut Vec<String>) -> String { let next = room.remove(0); let left = room.len(); format!("{next}, come in. {left} waiting.") }
pub fn door_sign(doctor: &str, free: bool) -> String { let state = if free { "free" } else { "busy" }; format!("{doctor} is {state}") }
pub fn let_ahead(room: &mut Vec<String>, position: i32) { if position > 0 { room.swap(position as usize, position as usize - 1); } }
