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

// === accept: swaps the person to the end and pops
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() {
        for i in index + 1..left.len() {
            left.swap(i - 1, i);
        }
        right.push(left.pop().unwrap());
    }
}

// === accept: split_off
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index >= left.len() {
        return;
    }
    let mut rest = left.split_off(index);
    right.push(rest.remove(0));
    left.append(&mut rest);
}

// === accept: two new lists
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    let mut stay: Vec<String> = Vec::new();
    for i in 0..left.len() {
        if i == index {
            right.push(left[i].clone());
        } else {
            stay.push(left[i].clone());
        }
    }
    *left = stay;
}

// === accept: a reference first, then remove
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() {
        let person = &left[index];
        right.push(person.to_string());
        left.remove(index);
    }
}

// === accept: an empty branch
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index >= left.len() {
    } else {
        let person = left.remove(index);
        right.push(person);
    }
}

// === accept: checks for empty, then the last index
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if left.is_empty() || index > left.len() - 1 {
        return;
    }
    right.push(left.remove(index));
}

// === accept: retain with a counter
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    let mut i = 0;
    left.retain(|name| {
        let stays = i != index;
        if !stays {
            right.push(name.clone());
        }
        i += 1;
        stays
    });
}

// === accept: splice and extend
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if let Some(end) = index.checked_add(1) {
        if end <= left.len() {
            right.extend(left.splice(index..end, []));
        }
    }
}

// === accept: match on the comparison
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    match index < left.len() {
        true => right.push(left.remove(index)),
        false => {}
    }
}

// === accept: the length in a variable, and a print
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    let people = left.len();
    if people > index {
        let person = left.remove(index);
        println!("{person} changes the queue");
        right.push(person);
        println!("{left:?} {right:?}");
    }
}

// === accept: a mut parameter and a loop with break
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    for i in 0..left.len() {
        if i == index {
            let person = left.remove(i);
            right.push(person);
            break;
        }
    }
}

// === reject: index 0 is left out
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index > 0 && index < left.len() {
        right.push(left.remove(index));
    }
}

// === reject: the last person can't change
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index + 1 < left.len() {
        right.push(left.remove(index));
    }
}

// === reject: looks the person up by name
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() {
        let name = left[index].clone();
        for i in 0..left.len() {
            if left[i] == name {
                left.remove(i);
                break;
            }
        }
        right.push(name);
    }
}

// === reject: inserted at the same index
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() {
        let person = left.remove(index);
        if index <= right.len() {
            right.insert(index, person);
        } else {
            right.push(person);
        }
    }
}

// === reject: no name twice in the other queue
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() {
        let person = left.remove(index);
        if !right.contains(&person) {
            right.push(person);
        }
    }
}

// === reject: an empty name if there is nobody
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() {
        right.push(left.remove(index));
    } else {
        right.push(String::new());
    }
}

// === reject: the two trade places
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() {
        let person = left.remove(index);
        if right.len() > 0 {
            let other = right.remove(0);
            left.insert(index, other);
        }
        right.push(person);
    }
}

// === reject: only if the other queue has people
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() && right.len() > 0 {
        right.push(left.remove(index));
    }
}

// === reject: the index goes round
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if left.len() > 0 {
        let i = index % left.len();
        right.push(left.remove(i));
    }
}

// === reject: an empty place is left behind
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() {
        right.push(left[index].clone());
        left[index] = String::new();
    }
}

// === reject: swap_remove
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() {
        right.push(left.swap_remove(index));
    }
}

// === reject: the longer of the two lengths is checked
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < left.len() || index < right.len() {
        right.push(left.remove(index));
    }
}

// === reject: the other length is checked
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) {
    if index < right.len() {
        right.push(left.remove(index));
    }
}

// === reject: returns the second queue
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: usize) -> Vec<String> {
    if index < left.len() {
        right.push(left.remove(index));
    }
    right.clone()
}

// === reject: i32 as the index
pub fn change_queue(left: &mut Vec<String>, right: &mut Vec<String>, index: i32) {
    if (index as usize) < left.len() {
        right.push(left.remove(index as usize));
    }
}
