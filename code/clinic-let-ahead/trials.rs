// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: the number in a variable, and other names
pub fn let_ahead(room: &mut Vec<String>, position: usize) {
    if position != 0 {
        room.swap(position - 1, position);
    }
}

// === accept: a slice for let_ahead
pub fn let_ahead(room: &mut [String], place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === accept: clones in let_ahead
pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place == 0 {
        return;
    }
    let front = room[place - 1].clone();
    room[place - 1] = room[place].clone();
    room[place] = front;
}

// === accept: remove and insert
pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        let person = room.remove(place);
        room.insert(place - 1, person);
    }
}

// === accept: a loop for the pair
pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    for i in 1..room.len() {
        if i == place {
            room.swap(i - 1, i);
        }
    }
}

// === accept: saturating_sub
pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    room.swap(place, place.saturating_sub(1));
}

// === accept: a mut parameter that nobody asked for
pub fn let_ahead(room: &mut Vec<String>, place: usize) -> () {
    if place >= 1 {
        let other = place - 1;
        room.swap(other, place);
    }
}

// === reject: let_ahead is private
fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: let_ahead gets only a reader
pub fn let_ahead(room: &Vec<String>, place: usize) {
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: let_ahead changes a clone
pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    let mut room = room.clone();
    if place > 0 {
        room.swap(place, place - 1);
    }
}

// === reject: let_ahead goes back
pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    if place + 1 < room.len() {
        room.swap(place, place + 1);
    }
}

// === reject: position 0 changes with the last
pub fn let_ahead(room: &mut Vec<String>, place: usize) {
    let front = if place == 0 { room.len() - 1 } else { place - 1 };
    room.swap(place, front);
}

// === reject: let_ahead gives back the room
pub fn let_ahead(room: &mut Vec<String>, place: usize) -> Vec<String> {
    if place > 0 {
        room.swap(place, place - 1);
    }
    room.clone()
}

// === accept: let_ahead: swap
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }

// === accept: let_ahead: two clones
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position == 0 { return; } let front = room[position - 1].clone(); room[position - 1] = room[position].clone(); room[position] = front; }

// === accept: let_ahead: remove and insert
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { let who = room.remove(position); room.insert(position - 1, who); } }

// === accept: let_ahead: a slice
pub fn let_ahead(room: &mut [String], position: usize) { if position != 0 { room.swap(position - 1, position) } }

// === accept: let_ahead: saturating_sub
pub fn let_ahead(room: &mut Vec<String>, position: usize) { room.swap(position.saturating_sub(1), position); }

// === accept: let_ahead: a loop
pub fn let_ahead(room: &mut Vec<String>, position: usize) { for i in 1..room.len() { if i == position { room.swap(i - 1, i); } } }

// === accept: let_ahead: gives back ()
pub fn let_ahead(names: &mut Vec<String>, index: usize) -> () { if index >= 1 { let person = names.remove(index); names.insert(index - 1, person); } }

// === accept: let_ahead: mem::take
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position == 0 { return; } let who = std::mem::take(&mut room[position]); let front = std::mem::replace(&mut room[position - 1], who); room[position] = front; }

// === reject: let_ahead: panics for 0
pub fn let_ahead(room: &mut Vec<String>, position: usize) { room.swap(position, position - 1); }

// === reject: let_ahead: goes round to the end for 0
pub fn let_ahead(room: &mut Vec<String>, position: usize) { let n = room.len(); room.swap(position, (position + n - 1) % n); }

// === reject: let_ahead: with the one behind
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position + 1 < room.len() { room.swap(position, position + 1); } }

// === reject: let_ahead: to the very front
pub fn let_ahead(room: &mut Vec<String>, position: usize) { let who = room.remove(position); room.insert(0, who); }

// === reject: let_ahead: swaps with the first
pub fn let_ahead(room: &mut Vec<String>, position: usize) { room.swap(position, 0); }

// === reject: let_ahead: turned round
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room[..=position].reverse(); } }

// === reject: let_ahead: not the last one
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 && position + 1 < room.len() { room.swap(position, position - 1); } }

// === reject: let_ahead: not position 1
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 1 { room.swap(position, position - 1); } }

// === reject: let_ahead: copies the name
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room[position - 1] = room[position].clone(); } }

// === reject: let_ahead: gives back the list
pub fn let_ahead(room: &mut Vec<String>, position: usize) -> Vec<String> { if position > 0 { room.swap(position, position - 1); } room.clone() }

// === reject: let_ahead: gives back a bool
pub fn let_ahead(room: &mut Vec<String>, position: usize) -> bool { if position > 0 { room.swap(position, position - 1); } position > 0 }

// === reject: let_ahead: takes the list
pub fn let_ahead(mut room: Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }

// === reject: let_ahead: counts from 1
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 1 { room.swap(position - 1, position - 2); } }

// === reject: let_ahead: does nothing for the same name in front, and two for others
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position == 0 { return; } let mut p = position - 1; while p > 0 && room[p] == room[position] { p -= 1; } room.swap(position, p); }

// === reject: let_ahead: not public
fn let_ahead(room: &mut Vec<String>, position: usize) { if position > 0 { room.swap(position, position - 1); } }

// === accept: let_ahead: mut Vec with a match
pub fn let_ahead(room: &mut Vec<String>, position: usize) { match position { 0 => {} p => room.swap(p - 1, p) } }

// === accept: let_ahead: any type of list
pub fn let_ahead<T>(room: &mut [T], position: usize) { if position > 0 { room.swap(position - 1, position); } }

// === accept: let_ahead: checked_sub
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if let Some(front) = position.checked_sub(1) { room.swap(front, position); } }

// === accept: let_ahead: a new list
pub fn let_ahead(room: &mut Vec<String>, position: usize) { if position == 0 { return; } let mut new = Vec::new(); for i in 0..room.len() { if i == position - 1 { new.push(room[position].clone()); } else if i == position { new.push(room[position - 1].clone()); } else { new.push(room[i].clone()); } } *room = new; }

// === reject: let_ahead: remove and insert at the same place
pub fn let_ahead(room: &mut Vec<String>, position: usize) { let who = room.remove(position); room.insert(position, who); }

// === reject: let_ahead: goes ahead of all with an empty name
pub fn let_ahead(room: &mut Vec<String>, position: usize) { let mut p = position; while p > 0 { room.swap(p, p - 1); p -= 1; if !room[p + 1].is_empty() { break; } } }

// === reject: let_ahead: position as i32
pub fn let_ahead(room: &mut Vec<String>, position: i32) { if position > 0 { room.swap(position as usize, position as usize - 1); } }

// === accept: a slice as the parameter
pub fn let_ahead(room: &mut [String], index: usize) {
    if index != 0 {
        room.swap(index - 1, index);
    }
}

// === accept: return early for the first person
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index == 0 {
        return;
    }
    let person = room.remove(index);
    room.insert(index - 1, person);
}

// === accept: take the one in front out and put them behind
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index >= 1 {
        let front = room.remove(index - 1);
        room.insert(index, front);
    }
}

// === accept: clones, by index
pub fn let_ahead(people: &mut Vec<String>, number: usize) {
    if number > 0 {
        let person = people[number].clone();
        people[number] = people[number - 1].clone();
        people[number - 1] = person;
    }
}

// === accept: a loop that builds a new list
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    let mut new: Vec<String> = Vec::new();
    for i in 0..room.len() {
        if index > 0 && i == index - 1 {
            new.push(room[index].clone());
        } else if index > 0 && i == index {
            new.push(room[index - 1].clone());
        } else {
            new.push(room[i].clone());
        }
    }
    *room = new;
}

// === accept: a loop with a swap inside
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    for i in 1..room.len() {
        if i == index {
            room.swap(i - 1, i);
        }
    }
}

// === accept: match, and an explicit empty result
pub fn let_ahead(room: &mut Vec<String>, index: usize) -> () {
    match index {
        0 => {}
        _ => room.swap(index, index - 1),
    }
}

// === accept: std::mem::take
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 0 {
        let a = std::mem::take(&mut room[index]);
        let b = std::mem::replace(&mut room[index - 1], a);
        room[index] = b;
    }
}

// === accept: push_str onto emptied strings
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 0 {
        let a = room[index].clone();
        let b = room[index - 1].clone();
        room[index].clear();
        room[index].push_str(&b);
        room[index - 1].clear();
        room[index - 1].push_str(&a);
    }
}

// === accept: prints as well
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 0 {
        println!("{} goes ahead of {}", room[index], room[index - 1]);
        room.swap(index, index - 1);
        println!("{room:?}");
    }
}

// === reject: the first person changes places with the second
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index == 0 && room.len() > 1 {
        room.swap(0, 1);
    } else if index > 0 {
        room.swap(index, index - 1);
    }
}

// === reject: index 1 left out too
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 1 {
        room.swap(index, index - 1);
    }
}

// === reject: removed and put back at the same place
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 0 {
        let person = room.remove(index);
        room.insert(index, person);
    }
}

// === reject: the name is there twice
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 0 {
        let person = room[index].clone();
        room.insert(index - 1, person);
    }
}

// === reject: overwritten before it was kept
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 0 {
        room[index - 1] = room[index].clone();
        room[index] = room[index - 1].clone();
    }
}

// === reject: returns the list
pub fn let_ahead(room: &mut Vec<String>, index: usize) -> &mut Vec<String> {
    if index > 0 {
        room.swap(index, index - 1);
    }
    room
}

// === reject: takes the list and changes only its own
pub fn let_ahead(mut room: Vec<String>, index: usize) {
    if index > 0 {
        room.swap(index, index - 1);
    }
}

// === reject: looks the person up by name
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    let name = room[index].clone();
    for i in 1..room.len() {
        if room[i] == name {
            room.swap(i, i - 1);
            return;
        }
    }
}

// === reject: goes all the way to the front, step by step
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    for i in (1..=index).rev() {
        room.swap(i, i - 1);
    }
}

// === reject: everybody moves by one
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    for i in 1..=index {
        room.swap(i, i - 1);
    }
}

// === reject: the index counted from 1
pub fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 1 {
        room.swap(index - 1, index - 2);
    }
}

// === reject: not pub
fn let_ahead(room: &mut Vec<String>, index: usize) {
    if index > 0 {
        room.swap(index, index - 1);
    }
}

// === reject: a u32 index
pub fn let_ahead(room: &mut Vec<String>, index: u8) {
    if index > 0 {
        room.swap(index as usize, index as usize - 1);
    }
}
