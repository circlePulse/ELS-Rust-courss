pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 0 {
        room.swap(index, index - 1);
    }
}
