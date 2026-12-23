pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    room.push(name.clone());
    let number = room.len();
    format!("{name}, you are number {number}.")
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room[0].clone();
    room.remove(0);
    let left = room.len();
    format!("{next}, come in. {left} waiting.")
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    let sign = format!("{doctor} is {state}");
    sign
}

pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        let person = room[place].clone();
        room[place] = room[place - 1].clone();
        room[place - 1] = person;
    }
}
