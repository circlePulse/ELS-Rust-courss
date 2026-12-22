// === accept: swaps the two lists, so the variable called copy holds the originals
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut copy = room.clone();
    std::mem::swap(&mut room, &mut copy);
    (copy, room)
}

// === accept: moves every coat to a new room and writes it down on the way
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut new_room = Vec::new();
    let mut list = Vec::new();
    for coat in room {
        list.push(format!("{coat}"));
        new_room.push(coat);
    }
    return (new_room, list);
}

// === accept: while loop with a counter
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list: Vec<String> = Vec::with_capacity(room.len());
    let mut i = 0;
    while i < room.len() {
        list.push(room[i].to_string());
        i += 1;
    }
    (room, list)
}

// === accept: recursion that cuts the room in half
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    match room.len() {
        0 => (room, vec![]),
        1 => {
            let only = room[0].clone();
            (room, vec![only])
        }
        n => {
            let back = room.split_off(n / 2);
            let (mut room, mut list) = inventory(room);
            let (back, back_list) = inventory(back);
            room.extend(back);
            list.extend(back_list);
            (room, list)
        }
    }
}

// === accept: takes the coats off from the end and turns both lists round
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut kept = vec![];
    let mut list = vec![];
    while let Some(coat) = room.pop() {
        list.push(coat.clone());
        kept.push(coat);
    }
    kept.reverse();
    list.reverse();
    (kept, list)
}

// === accept: to_vec in a helper that only borrows
fn write_down(coats: &[String]) -> Vec<String> {
    coats.to_vec()
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = write_down(&room);
    (room, list)
}

// === accept: one expression, a match that clones before it moves
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    match room.clone() { list => (room, list) }
}

// === accept: a helper for any type that can be cloned
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    fn two_of<T: Clone>(thing: T) -> (T, T) {
        let second = thing.clone();
        (thing, second)
    }
    two_of(room)
}

// === accept: copies letter by letter
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room
        .iter()
        .map(|coat| coat.chars().collect::<String>())
        .collect();
    (room, list)
}

// === accept: from the front of a VecDeque to the back of two lists
use std::collections::VecDeque;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut queue = VecDeque::from(room);
    let mut coats = Vec::new();
    let mut notes = Vec::new();
    while let Some(coat) = queue.pop_front() {
        notes.push(String::from(coat.as_str()));
        coats.push(coat);
    }
    (coats, notes)
}

// === accept: fold that carries both lists along
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    room.into_iter()
        .fold((Vec::new(), Vec::new()), |(mut room, mut list), coat| {
            list.push(coat.to_owned());
            room.push(coat);
            (room, list)
        })
}

// === accept: early return for an empty room, comments that mention room.clone()
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    // (room, room.clone()) would not work: the room has moved by then.
    // (room.clone(), room) would work, but give the copies back as the room.
    if room.is_empty() {
        return (room, Vec::new());
    }
    let list = room.iter().cloned().collect::<Vec<_>>();
    (room, list)
}

// === accept: a struct for the cloakroom with a method for the list
struct Cloakroom {
    hooks: Vec<String>,
}

impl Cloakroom {
    fn list(&self) -> Vec<String> {
        let mut list = Vec::new();
        list.extend_from_slice(&self.hooks);
        list
    }
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let cloakroom = Cloakroom { hooks: room };
    let list = cloakroom.list();
    (cloakroom.hooks, list)
}

// === accept: takes each coat off its hook, leaves an empty text, and hangs it back
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for hook in room.iter_mut() {
        let coat = std::mem::take(hook);
        list.push(coat.clone());
        *hook = coat;
    }
    (room, list)
}

// === accept: puts the originals in the list first and then swaps them back one by one
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut copies = room.clone();
    let mut originals = room;
    copies.iter_mut().zip(originals.iter_mut()).for_each(|(a, b)| std::mem::swap(a, b));
    (copies, originals)
}

// === accept: copies the bytes of every coat
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for i in 0..room.len() {
        let bytes: Vec<u8> = room[i].bytes().collect();
        list.push(String::from_utf8(bytes).unwrap());
    }
    (room, list)
}

// === accept: a map from number to coat, which keeps the order of the numbers
use std::collections::BTreeMap;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let hooks: BTreeMap<usize, String> = room.into_iter().enumerate().collect();
    let list = hooks.values().cloned().collect();
    (hooks.into_values().collect(), list)
}

// === reject: the copies come back as the room, the originals as the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    (room.clone(), room)
}

// === reject: both lists are copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    let room = room.to_vec();
    (room, list)
}

// === reject: extend_from_within, but the two halves are mixed up
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let coats = room.len();
    room.extend_from_within(..);
    let second_half = room.split_off(coats);
    (second_half, room)
}

// === reject: the list is the wrong way round
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut kept = Vec::new();
    let mut list = Vec::new();
    while let Some(coat) = room.pop() {
        list.push(coat.clone());
        kept.push(coat);
    }
    kept.reverse();
    (kept, list)
}

// === reject: counts the coats in a u8
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let count = room.len() as u8;
    let mut list = Vec::new();
    for i in 0..count {
        list.push(room[i as usize].clone());
    }
    (room, list)
}

// === reject: trims the copies
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.iter().map(|coat| coat.trim().to_string()).collect();
    (room, list)
}

// === reject: copies byte by byte as chars, which breaks accents and emoji
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room
        .iter()
        .map(|coat| coat.bytes().map(|b| b as char).collect())
        .collect();
    (room, list)
}

// === reject: one long text cut at the line ends, wrong for coats with \n and for an empty room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let all = room.join("\n");
    let list = all.split('\n').map(String::from).collect();
    (room, list)
}

// === reject: panics if the room is empty
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = vec![room[0].clone()];
    for coat in &room[1..] {
        list.push(coat.clone());
    }
    (room, list)
}

// === reject: the last coat is missing in the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for i in 1..room.len() {
        list.push(room[i - 1].clone());
    }
    (room, list)
}

// === reject: numbers in front of the coats in the list
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = Vec::new();
    for (i, coat) in room.iter().enumerate() {
        list.push(format!("{i}: {coat}"));
    }
    (room, list)
}

// === reject: for long coats the original goes to the list and the copy into the room
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut kept = Vec::new();
    let mut list = Vec::new();
    for coat in room {
        let copy = coat.clone();
        if coat.len() <= 50 {
            kept.push(coat);
            list.push(copy);
        } else {
            kept.push(copy);
            list.push(coat);
        }
    }
    (kept, list)
}

// === reject: only the last coat in the room is a copy
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = room.clone();
    if let Some(last) = room.pop() {
        room.push(last.clone());
        list.pop();
        list.push(last);
    }
    (room, list)
}

// === reject: only the coat in the middle changes places with its copy
pub fn inventory(mut room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut list = room.clone();
    let middle = room.len() / 2;
    if room.len() > 2 {
        std::mem::swap(&mut room[middle], &mut list[middle]);
    }
    (room, list)
}

// === reject: of coats with the same text, the later ones in the room become copies
use std::collections::HashMap;

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    let mut first: HashMap<String, usize> = HashMap::new();
    let mut kept: Vec<String> = Vec::new();
    for coat in room {
        if let Some(&at) = first.get(&coat) {
            let again = kept[at].clone();
            kept.push(again);
        } else {
            first.insert(coat.clone(), kept.len());
            kept.push(coat);
        }
    }
    (kept, list)
}

// === reject: the room is copied when the list has no space left
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    let mut kept = room;
    if kept.len() == kept.capacity() {
        let mut bigger = Vec::with_capacity(kept.len() + 1);
        bigger.extend_from_slice(&kept);
        kept = bigger;
    }
    (kept, list)
}

// === reject: the list goes on from one call to the next
use std::cell::RefCell;

thread_local! {
    static OFFICE: RefCell<Vec<String>> = RefCell::new(Vec::new());
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = OFFICE.with(|office| {
        let mut office = office.borrow_mut();
        office.extend(room.iter().cloned());
        office.clone()
    });
    (room, list)
}

// === reject: makes the list only once and gives out the same one ever after
use std::sync::OnceLock;

static LIST: OnceLock<Vec<String>> = OnceLock::new();

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = LIST.get_or_init(|| room.clone()).clone();
    (room, list)
}
