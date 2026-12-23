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
