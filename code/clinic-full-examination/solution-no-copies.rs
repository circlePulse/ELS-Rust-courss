pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let number = room.len() + 1;
    let sentence = format!("{name}, you are number {number}.");
    room.push(name);
    sentence
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    let left = room.len();
    format!("{next}, come in. {left} waiting.")
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place - 1, place);
    }
}
