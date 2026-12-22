pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat.clone());
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    todo!()
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    todo!()
}
