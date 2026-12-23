pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    room.swap(index, index - 1);
}
