pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    let mut copy = room.clone();
    if index > 0 {
        copy.swap(index, index - 1);
    }
}
