pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index + 1 < room.len() {
        room.swap(index, index + 1);
    }
}
