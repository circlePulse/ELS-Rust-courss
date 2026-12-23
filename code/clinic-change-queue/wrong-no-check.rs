pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    let person = from.remove(index);
    to.push(person);
}
