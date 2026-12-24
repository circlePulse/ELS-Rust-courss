pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len());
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
