pub fn arrive(
    room: &mut Vec<String>,
    name: String,
) -> String {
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

// Write let_ahead here.
