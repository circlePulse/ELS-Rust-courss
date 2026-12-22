// === accept: the way of the hints
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.remove(number);
    (room, coat)
}

// === accept: turns the coat to the end and pops it
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    room[number..].rotate_left(1);
    let coat = room.pop().unwrap();
    (room, coat)
}

// === accept: carries the coat to the end, one swap at a time
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    for i in number + 1..room.len() {
        room.swap(i - 1, i);
    }
    match room.pop() {
        Some(coat) => (room, coat),
        None => unreachable!(),
    }
}

// === accept: for loop into a new room
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut others = Vec::new();
    let mut found = String::new();
    for (i, coat) in room.into_iter().enumerate() {
        if i == number {
            found = coat;
        } else {
            others.push(coat);
        }
    }
    (others, found)
}

// === accept: cuts the room in two and puts it together again
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut back = room.split_off(number).into_iter();
    let coat = back.next().unwrap();
    room.extend(back);
    (room, coat)
}

// === accept: split_off twice and append
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut after = room.split_off(number + 1);
    let coat = room.pop().expect("the number is valid");
    room.append(&mut after);
    (room, coat)
}

// === accept: retain_mut that takes the coat out while it counts
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = String::new();
    let mut i = 0;
    room.retain_mut(|c| {
        let wanted = i == number;
        if wanted {
            std::mem::swap(&mut coat, c);
        }
        i += 1;
        !wanted
    });
    (room, coat)
}

// === accept: by way of a VecDeque, which has a remove that gives an Option
use std::collections::VecDeque;

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut queue: VecDeque<String> = room.into();
    let Some(coat) = queue.remove(number) else {
        panic!("there is no coat with number {number}");
    };
    (queue.into(), coat)
}

// === accept: partition by number
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let (mut wanted, others): (Vec<_>, Vec<_>) = room
        .into_iter()
        .enumerate()
        .partition(|(i, _)| *i == number);
    let (_, coat) = wanted.remove(0);
    (others.into_iter().map(|(_, c)| c).collect(), coat)
}

// === accept: a map from number to coat
use std::collections::BTreeMap;

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut hooks: BTreeMap<usize, String> = room.into_iter().enumerate().collect();
    let coat = hooks.remove(&number).unwrap();
    (hooks.into_values().collect(), coat)
}

// === accept: every hook is an Option, and take empties one of them
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut hooks: Vec<Option<String>> = room.into_iter().map(Some).collect();
    let coat = hooks[number].take().unwrap();
    (hooks.into_iter().flatten().collect(), coat)
}

// === accept: recursion that cuts the room in half
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    if room.len() == 1 {
        return (vec![], room.pop().unwrap());
    }
    let half = room.len() / 2;
    let back = room.split_off(half);
    if number < half {
        let (mut room, coat) = hand_back(room, number);
        room.extend(back);
        (room, coat)
    } else {
        let (back, coat) = hand_back(back, number - half);
        room.extend(back);
        (room, coat)
    }
}

// === accept: checks the number first, which is not needed
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    if number >= room.len() {
        // cannot happen, the number is always valid
        return (room, String::from("no such coat"));
    }
    let coat = room.remove(number);
    (room, coat)
}

// === accept: takes coats off the end and hangs them back
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut arm = Vec::new();
    while room.len() > number + 1 {
        arm.push(room.pop().unwrap());
    }
    let coat = room.pop().unwrap();
    while let Some(other) = arm.pop() {
        room.push(other);
    }
    (room, coat)
}

// === accept: a struct with a method, and a tuple that is built from its parts
struct Hooks(Vec<String>);

impl Hooks {
    fn give(&mut self, number: usize) -> String {
        self.0.remove(number)
    }
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut hooks = Hooks(room);
    let mut result = (Vec::new(), hooks.give(number));
    result.0 = hooks.0;
    result
}

// === accept: splice with nothing to put in
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat: Vec<String> = room.splice(number..number + 1, []).collect();
    (room, coat.into_iter().next().unwrap())
}

// === accept: clones the coat for a message, but gives back the original
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let copy = room[number].clone();
    let coat = room.remove(number);
    assert_eq!(copy, coat);
    (room, coat)
}

// === accept: extract_if with a counter (again)
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut seen = 0;
    let coat = room
        .extract_if(.., |_| {
            seen += 1;
            seen == number + 1
        })
        .last()
        .unwrap();
    (room, coat)
}

// === accept: the room moves to a list that is just big enough, the coats stay the same
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    room.shrink_to_fit();
    (room, coat)
}

// === reject: searches for the text and takes the first coat that has it
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let text = room[number].clone();
    let at = room.iter().position(|c| *c == text).unwrap();
    let coat = room.remove(at);
    (room, coat)
}

// === reject: removes all coats with the same text
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = std::mem::take(&mut room[number]);
    let mut i = 0;
    room.retain(|c| {
        i += 1;
        i != number + 1 && *c != coat
    });
    (room, coat)
}

// === reject: clears away all empty coats together with the empty hook
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = std::mem::take(&mut room[number]);
    room.retain(|c| !c.is_empty());
    (room, coat)
}

// === reject: the coats after the number are lost
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut back = room.split_off(number);
    let coat = back.remove(0);
    (room, coat)
}

// === reject: the coats after the number come first
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut after = room.split_off(number + 1);
    let coat = room.pop().unwrap();
    after.append(&mut room);
    (after, coat)
}

// === reject: only the coats after the number are copies
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let after = room[number + 1..].to_vec();
    room.truncate(number + 1);
    let coat = room.pop().unwrap();
    room.extend(after);
    (room, coat)
}

// === reject: does not compile, moves the coat out with an index
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room[number];
    room.remove(number);
    (room, coat)
}

// === reject: a clone only for the last coat
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    if number + 1 == room.len() {
        let coat = room.last().unwrap().clone();
        room.truncate(number);
        return (room, coat);
    }
    let coat = room.remove(number);
    (room, coat)
}

// === reject: a clone only for the first coat
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = room[0].clone();
    let mut others = Vec::new();
    for (i, c) in room.into_iter().enumerate() {
        if i != number {
            others.push(c);
        } else if i > 0 {
            coat = c;
        }
    }
    (others, coat)
}

// === reject: the number goes through a u8
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let hook = number as u8;
    let coat = room.remove(hook as usize);
    (room, coat)
}

// === reject: looks for the coat among the first 100 only
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut others = room;
    for i in 0..100 {
        if i == number {
            let coat = others.remove(i);
            return (others, coat);
        }
    }
    (others, String::new())
}

// === reject: the number stays set after the first call
use std::sync::OnceLock;

static NUMBER: OnceLock<usize> = OnceLock::new();

pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let hook = *NUMBER.get_or_init(|| number);
    let coat = room.remove(hook.min(room.len() - 1));
    (room, coat)
}

// === reject: hands back coats without the white space around them
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = room.remove(number);
    coat.truncate(coat.trim_end().len());
    let front = coat.len() - coat.trim_start().len();
    coat.drain(..front);
    (room, coat)
}

// === reject: panics for the last coat
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = std::mem::take(&mut room[number]);
    let mut i = number;
    loop {
        room.swap(i, i + 1);
        i += 1;
        if i == room.len() - 1 {
            break;
        }
    }
    std::mem::swap(&mut coat, &mut room[i]);
    let coat = room.pop().unwrap();
    (room, coat)
}

// === reject: long coats come back as a second text
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    if coat.len() > 127 {
        let mut long = String::new();
        for c in coat.chars() {
            long.push(c);
        }
        return (room, long);
    }
    (room, coat)
}

// === reject: sorts the coats that stay
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    room.sort();
    (room, coat)
}

// === reject: copies the coats that stay into a smaller list when more than half of it is empty
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    if room.len() * 2 < room.capacity() {
        room = room.iter().cloned().collect();
    }
    (room, coat)
}
