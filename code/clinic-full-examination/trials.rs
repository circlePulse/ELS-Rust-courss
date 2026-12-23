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
