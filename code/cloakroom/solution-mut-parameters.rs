pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    (room, list)
}

pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    (room, coat)
}
