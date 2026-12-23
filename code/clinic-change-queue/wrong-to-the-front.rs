pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        let person = from.remove(index);
        to.insert(0, person);
    }
}
