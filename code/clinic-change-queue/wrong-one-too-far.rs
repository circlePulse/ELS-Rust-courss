pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index <= from.len() {
        to.push(from.remove(index));
    }
}
