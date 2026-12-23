// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: all in one line
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        to.push(from.remove(index));
    }
}

// === accept: returns early
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index >= from.len() {
        return;
    }
    let person = from.remove(index);
    to.push(person);
}

// === accept: other names
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, place: usize) {
    if place < left.len() {
        let name = left.remove(place);
        right.push(name);
    }
}

// === accept: clones, then removes
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        let person = from[index].clone();
        to.push(person);
        from.remove(index);
    }
}

// === accept: checks for an empty queue as well
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if from.is_empty() || index > from.len() - 1 {
        return;
    }
    to.push(from.remove(index));
}

// === accept: goes through all indexes
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    for i in 0..from.len() {
        if i == index {
            to.push(from.remove(i));
            return;
        }
    }
}

// === accept: builds a new first queue
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    let mut stay = Vec::new();
    for i in 0..from.len() {
        if i == index {
            to.push(from[i].clone());
        } else {
            stay.push(from[i].clone());
        }
    }
    *from = stay;
}

// === accept: uses get
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if from.get(index).is_some() {
        to.push(from.remove(index));
    }
}

// === accept: drain and extend
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        to.extend(from.drain(index..index + 1));
    }
}

// === accept: inserts at the end
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        let end = to.len();
        to.insert(end, from.remove(index));
    }
}

// === accept: any type of element
pub fn change_queue<T>(from: &mut Vec<T>, to: &mut Vec<T>, index: usize) {
    if index < from.len() {
        to.push(from.remove(index));
    }
}

// === accept: says that it returns nothing
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) -> () {
    let count = from.len();
    if count > index {
        let person: String = from.remove(index);
        to.push(person);
    }
}

// === accept: take, then remove
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        let person = std::mem::take(&mut from[index]);
        from.remove(index);
        to.push(person);
    }
}

// === reject: only removes
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        from.remove(index);
        println!("{}", to.len());
    }
}

// === reject: changes the order of those who stay
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        to.push(from.swap_remove(index));
    }
}

// === reject: always the first person
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        to.push(from.remove(0));
    }
}

// === reject: always the last person
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        to.push(from.remove(from.len() - 1));
    }
}

// === reject: moves the last person if the index is too large
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if from.len() > 0 {
        let i = index.min(from.len() - 1);
        to.push(from.remove(i));
    }
}

// === reject: checks only for an empty queue
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if from.len() > 0 {
        to.push(from.remove(index));
    }
}

// === reject: changes clones
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    let mut left = from.clone();
    let mut right = to.clone();
    if index < left.len() {
        right.push(left.remove(index));
    }
}

// === reject: shared references
pub fn change_queue(from: &Vec<String>, to: &Vec<String>, index: usize) {
    if index < from.len() {
        to.push(from.remove(index));
    }
}

// === reject: takes both queues
pub fn change_queue(mut from: Vec<String>, mut to: Vec<String>, index: usize) {
    if index < from.len() {
        to.push(mut from.remove(index));
    }
}

// === reject: slices
pub fn change_queue(from: &mut [String], to: &mut [String], index: usize) {
    if index < from.len() {
        to.push(from.remove(index));
    }
}

// === reject: private
fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        to.push(from.remove(index));
    }
}

// === reject: the wrong way round
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < to.len() {
        from.push(to.remove(index));
    }
}

// === reject: the index comes first
pub fn change_queue(index: usize, from: &mut Vec<String>, to: &mut Vec<String>) {
    if index < from.len() {
        to.push(from.remove(index));
    }
}

// === reject: everybody from the index on
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    while index < from.len() {
        to.push(from.remove(index));
    }
}

// === reject: pushes a reference
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        let person = &from[index];
        to.push(person);
        from.remove(index);
    }
}

// === reject: returns the person
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) -> String {
    if index < from.len() {
        let person = from.remove(index);
        to.push(person.clone());
        return person;
    }
    String::new()
}

// === reject: counts from 1
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index > 0 && index <= from.len() {
        to.push(from.remove(index - 1));
    }
}
