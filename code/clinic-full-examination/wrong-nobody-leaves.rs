pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = &room[0];
    let left = room.len() - 1;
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
