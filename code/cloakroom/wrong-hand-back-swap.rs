pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    (room, list)
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.swap_remove(number);
    (room, coat)
}
