pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 0 {
        let person = &mut room[index];
        let front = &mut room[index - 1];
        let kept = person.clone();
        *person = front.clone();
        *front = kept;
    }
}
