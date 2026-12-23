pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    room.push(name);
    let number = room.len();
    format!("{}, you are number {number}.", room[number - 1])
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = &room[0];
    let left = room.len() - 1;
    let sentence = format!("{next}, come in. {left} waiting.");
    room.remove(0);
    sentence
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let mut sign = doctor.to_string();
    if free {
        sign.push_str(" is free");
    } else {
        sign.push_str(" is busy");
    }
    sign
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place == 0 {
        return;
    }
    room.swap(place, place - 1);
}
