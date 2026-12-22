// More right and wrong answers for the course check to try. Learners never see this file.

// The rest of the project, which is the same for every answer here.
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let l = room.clone();
    (room, l)
}

// === accept: removes the coat by its number
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    (room, coat)
}

// === accept: drains a stretch of one coat and takes the only item
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut rest = room;
    let mut taken: Vec<String> = rest.drain(number..number + 1).collect();
    let coat = taken.pop().unwrap();
    (rest, coat)
}

// === accept: cuts the room in two, takes the first of the second part and joins them again
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut front = room;
    let mut back = front.split_off(number);
    let coat = back.remove(0);
    front.append(&mut back);
    (front, coat)
}

// === accept: swaps the coat for an empty text and then removes the empty text
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let mut coat = String::new();
    std::mem::swap(&mut coat, &mut room[number]);
    // the hanger is empty now, take the hanger away too
    room.remove(number);
    (room, coat)
}

// === accept: swaps the coat step by step to the end and pops it
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    for i in number..room.len() - 1 {
        room.swap(i, i + 1);
    }
    match room.pop() {
        Some(coat) => (room, coat),
        None => panic!("the room was empty"),
    }
}

// === accept: turns the part from the coat on by one place and pops the coat
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    // [a, B, c, d] -> [a, c, d, B]
    room[number..].rotate_left(1);
    let coat = room.pop().expect("number is valid");
    (room, coat)
}

// === accept: filters the room with a counter and takes the coat out on the way
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut found = String::new();
    let mut i = 0;
    room.retain_mut(|c| {
        let keep = i != number;
        if !keep {
            found = std::mem::take(c);
        }
        i += 1;
        keep
    });
    (room, found)
}

// === accept: takes coats off the end until it reaches the right one and hangs the others back
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let mut in_my_arms: Vec<String> = Vec::new();

    while room.len() > number + 1 {
        in_my_arms.push(room.pop().unwrap());
    }
    let coat = room.pop().unwrap();

    // last one taken goes back first
    while !in_my_arms.is_empty() {
        room.push(in_my_arms.pop().unwrap());
    }
    (room, coat)
}

// === accept: sends every coat around once and keeps the right one out
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut result: Option<String> = None;
    let total = room.len();
    for i in 0..total {
        let current = room.remove(0);
        if i == number {
            result = Some(current);
        } else {
            room.push(current);
        }
    }
    (room, result.unwrap())
}

// === accept: uses swap_remove and then repairs the order
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.swap_remove(number);
    // the coat from the end now hangs at `number`, bring it back to the end
    if number < room.len() {
        let was_last = room.remove(number);
        room.push(was_last);
    }
    (room, coat)
}

// === accept: looks at every number in a loop and returns early at the right one
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    for i in 0..room.len() {
        println!("looking at hanger {i}");
        if i == number {
            let coat = room.remove(i);
            return (room, coat);
        }
    }
    unreachable!("the number is always valid")
}

// === accept: a helper borrows the room and gives back the coat
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coats = room;
    let c = take_from(&mut coats, number);
    return (coats, c);
}

fn take_from(coats: &mut Vec<String>, index: usize) -> String {
    coats.remove(index)
}

// === accept: turns the room around, counts from the other side and turns it back
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    room.reverse();
    let from_the_end = room.len() - 1 - number;
    let coat = room.remove(from_the_end);
    room.reverse();
    (room, coat)
}

// === accept: checks the number first and clones the coat only for a message
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    if number >= room.len() {
        // should not happen
        return (room, String::new());
    }
    let label = room[number].clone();
    let mut room = room;
    let coat = room.remove(number);
    println!("handing back {label}, {} left", room.len());
    (room, coat)
}

// === accept: calls itself with a shorter room until the coat is the last one
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let last = room.pop().unwrap();
    if room.len() == number {
        return (room, last);
    }
    // not this one: hold it, look in the shorter room, hang it back
    let (mut room, coat) = hand_back(room, number);
    room.push(last);
    (room, coat)
}

// === accept: drain a one-item range
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.drain(number..=number).next().expect("valid number");
    (room, coat)
}

// === accept: split the list and join it again
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut tail = room.split_off(number);
    let coat = tail.remove(0);
    room.append(&mut tail);
    (room, coat)
}

// === accept: rotate the coat to the end and pop it
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    room[number..].rotate_left(1);
    let coat = room.pop().expect("valid number");
    (room, coat)
}

// === accept: bubble the coat to the end with swaps
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    for i in number..room.len() - 1 {
        room.swap(i, i + 1);
    }
    let coat = room.pop().unwrap();
    (room, coat)
}

// === accept: extract_if picks the numbered coat
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut index = 0;
    let coat = room
        .extract_if(.., |_| {
            index += 1;
            index - 1 == number
        })
        .next()
        .expect("valid number");
    (room, coat)
}

// === accept: partition by position
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let (mut taken, kept): (Vec<_>, Vec<_>) = room
        .into_iter()
        .enumerate()
        .partition(|(i, _)| *i == number);
    let (_, coat) = taken.pop().expect("valid number");
    (kept.into_iter().map(|(_, c)| c).collect(), coat)
}

// === accept: loop that moves each coat to its place
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut kept = Vec::new();
    let mut wanted = None;
    for (i, coat) in room.into_iter().enumerate() {
        if i == number {
            wanted = Some(coat);
        } else {
            kept.push(coat);
        }
    }
    (kept, wanted.expect("valid number"))
}

// === accept: iterator by_ref take next and chain
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coats = room.into_iter();
    let mut kept: Vec<String> = coats.by_ref().take(number).collect();
    let Some(coat) = coats.next() else {
        unreachable!("the number is valid")
    };
    kept.extend(coats);
    (kept, coat)
}

// === accept: go through a double ended queue and remove
use std::collections::VecDeque;

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut queue: VecDeque<String> = room.into();
    let coat = queue.remove(number).expect("valid number");
    (queue.into(), coat)
}

// === accept: retain_mut moves the numbered coat out
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = String::new();
    let mut i = 0;
    room.retain_mut(|c| {
        let keep = i != number;
        if !keep {
            coat = std::mem::take(c);
        }
        i += 1;
        keep
    });
    (room, coat)
}

// === accept: take the coat then remove the empty hook
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = std::mem::take(&mut room[number]);
    room.remove(number);
    (room, coat)
}

// === accept: splice out the coat with nothing in its place
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut removed: Vec<String> = room.splice(number..number + 1, []).collect();
    let coat = removed.swap_remove(0);
    (room, coat)
}

// === accept: pop the later coats onto a stack and put them back
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut aside = Vec::new();
    while room.len() > number + 1 {
        aside.extend(room.pop());
    }
    let coat = room.pop().expect("valid number");
    room.extend(aside.into_iter().rev());
    (room, coat)
}

// === accept: return remove result straight from a generic helper
fn pluck<T>(mut items: Vec<T>, at: usize) -> (Vec<T>, T) {
    let item = items.remove(at);
    (items, item)
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    pluck(room, number)
}

// === accept: remove and return both
/// Milestone 3: take a coat out of the room, and return both.
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.remove(number);
    (room, coat)
}

// === accept: drain one item
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.drain(number..=number).next().unwrap();
    (room, coat)
}

// === accept: move everything through a loop and keep the one
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = None;
    let mut rest = Vec::new();
    for (i, c) in room.into_iter().enumerate() {
        if i == number {
            coat = Some(c);
        } else {
            rest.push(c);
        }
    }
    (rest, coat.unwrap())
}

// === accept: split_off, take the first, append back
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let mut tail = room.split_off(number);
    let coat = tail.remove(0);
    room.append(&mut tail);
    (room, coat)
}

// === accept: assert and print before remove
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    assert!(number < room.len());
    println!("taking coat {}", number);
    let coat = room.remove(number);
    (room, coat)
}

// === accept: remove then rebind the room
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat: String = room.remove(number);
    let rest = room;
    (rest, coat)
}

// === accept: helper function that removes
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    take_out(room, number)
}

fn take_out(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    (room, coat)
}

// === accept: Vec::remove by its path
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = Vec::remove(&mut room, number);
    (room, coat)
}

// === accept: splice out one item
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.splice(number..number + 1, std::iter::empty()).next().unwrap();
    (room, coat)
}

// === accept: partition with a placeholder coat
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = String::new();
    let mut rest = Vec::new();
    for (i, c) in room.into_iter().enumerate() {
        if i == number {
            coat = c;
        } else {
            rest.push(c);
        }
    }
    (rest, coat)
}

// === accept: remove and return the room under a new name
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.remove(number);
    let room_back = room;
    (room_back, coat)
}

// === accept: a drain over one place gives the coat
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.drain(number..=number).next().expect("the number is valid");
    (room, coat)
}

// === accept: the back of the room is split off, its first coat taken and the rest put back
use std::collections::VecDeque;

pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut back = VecDeque::from(room.split_off(number));
    let coat = back.pop_front().unwrap();
    room.extend(back);
    (room, coat)
}

// === accept: one place is spliced with nothing
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let taken: Vec<String> = room.splice(number..number + 1, std::iter::empty()).collect();
    let [coat] = <[String; 1]>::try_from(taken).unwrap();
    (room, coat)
}

// === accept: the tail is rotated so that the coat is last and can be popped
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    room[number..].rotate_left(1);
    let coat = room.pop().unwrap_or_default();
    (room, coat)
}

// === accept: extract_if runs over just one place
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.extract_if(number..=number, |_| true).last().unwrap();
    (room, coat)
}

// === accept: swap_remove is repaired by rotating the displaced coat back to the end
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.swap_remove(number);
    if let Some(tail) = room.get_mut(number..).filter(|tail| !tail.is_empty()) {
        tail.rotate_left(1);
    }
    (room, coat)
}

// === accept: the coat is swapped with its neighbours until it hangs at the end
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    for place in number + 1..room.len() {
        room.swap(place - 1, place);
    }
    let coat = room.pop().unwrap();
    (room, coat)
}

// === accept: a linked list is cut in front of the coat and joined again
use std::collections::LinkedList;

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut front: LinkedList<String> = room.into_iter().collect();
    let mut back = front.split_off(number);
    let coat = back.pop_front().unwrap();
    front.append(&mut back);
    (front.into_iter().collect(), coat)
}

// === accept: coats are kept under their numbers in a tree map and one is removed
use std::collections::BTreeMap;

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut hooks: BTreeMap<usize, String> = (0..).zip(room).collect();
    let coat = hooks.remove(&number).unwrap();
    (hooks.into_values().collect(), coat)
}

// === accept: the room is read with one iterator, before, at and after the number
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coats = room.into_iter();
    let mut rest: Vec<String> = coats.by_ref().take(number).collect();
    let coat = coats.next().unwrap();
    rest.extend(coats);
    (rest, coat)
}

// === accept: retain keeps count and takes the text out before its place is closed
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = String::new();
    let mut place = 0;
    room.retain_mut(|here| {
        let stays = place != number;
        if !stays {
            std::mem::swap(here, &mut coat);
        }
        place += 1;
        stays
    });
    (room, coat)
}

// === accept: every coat is pressed into a boxed str in an Option and one Option is emptied
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut hooks: Vec<Option<Box<str>>> = room.into_iter().map(|coat| Some(coat.into())).collect();
    let coat = hooks[number].take().map(String::from).unwrap();
    (hooks.into_iter().flatten().map(String::from).collect(), coat)
}

// === accept: the coat is read with a raw pointer and the gap is closed by hand
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    assert!(number < room.len());
    let last = room.len() - 1;
    // SAFETY: number is inside the list, and set_len(0) keeps anything from being dropped twice.
    let coat = unsafe {
        room.set_len(0);
        let place = room.as_mut_ptr().add(number);
        let coat = place.read();
        place.copy_from(place.add(1), last - number);
        room.set_len(last);
        coat
    };
    (room, coat)
}

// === accept: the numbered coats are partitioned by whether the number matches
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let (mut wanted, others): (Vec<_>, Vec<_>) =
        room.into_iter().enumerate().partition(|(place, _)| *place == number);
    let (_, coat) = wanted.remove(0);
    (others.into_iter().map(|(_, other)| other).collect(), coat)
}

// === accept: two channels sort the coats, one for the guest and one for the room
use std::sync::mpsc;

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let (to_guest, guest) = mpsc::channel();
    let (to_rail, rail) = mpsc::channel();
    for (place, coat) in room.into_iter().enumerate() {
        let door = if place == number { &to_guest } else { &to_rail };
        door.send(coat).unwrap();
    }
    drop(to_rail);
    (rail.iter().collect(), guest.recv().unwrap())
}

// === accept: the wanted coat gets the highest key, then the room is sorted and popped
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut tagged: Vec<(usize, String)> = room.into_iter().enumerate().collect();
    tagged[number].0 = usize::MAX;
    tagged.sort_unstable_by_key(|(tag, _)| *tag);
    let (_, coat) = tagged.pop().unwrap();
    (tagged.into_iter().map(|(_, other)| other).collect(), coat)
}

// === accept: coats are popped onto a stack until the wanted one is reached
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut stack = Vec::new();
    while room.len() > number + 1 {
        stack.extend(room.pop());
    }
    let coat = room.pop().unwrap();
    while let Some(other) = stack.pop() {
        room.push(other);
    }
    (room, coat)
}

// === accept: the removed coat is shrunk to a boxed str before it is returned
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat: Box<str> = room.remove(number).into_boxed_str();
    (room, coat.into())
}

// === accept: drain a range of one
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat: String = room.drain(number..=number).collect::<Vec<_>>().remove(0);
    (room, coat)
}

// === accept: unsafe read and shift
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let len = room.len();
    assert!(number < len);
    // SAFETY: number < len; the read value is overwritten by the shift and the
    // duplicate last slot is cut off by set_len without being dropped.
    let coat = unsafe {
        let p = room.as_mut_ptr().add(number);
        let coat = std::ptr::read(p);
        std::ptr::copy(p.add(1), p, len - number - 1);
        room.set_len(len - 1);
        coat
    };
    (room, coat)
}

// === accept: pop onto a side stack and push back
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut side = Vec::new();
    while room.len() > number + 1 {
        side.push(room.pop().unwrap());
    }
    let coat = room.pop().unwrap();
    while let Some(c) = side.pop() {
        room.push(c);
    }
    (room, coat)
}

// === accept: recursion that pops and restores
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = dig(&mut room, number);
    (room, coat)
}

fn dig(room: &mut Vec<String>, number: usize) -> String {
    let top = room.pop().expect("number is valid");
    if room.len() == number {
        top
    } else {
        let coat = dig(room, number);
        room.push(top);
        coat
    }
}

// === accept: swap remove then rotate the moved coat back
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.swap_remove(number);
    if number < room.len() {
        room[number..].rotate_left(1);
    }
    (room, coat)
}

// === accept: extract_if with a position counter
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut seen = 0;
    let coat = room
        .extract_if(.., |_| {
            let hit = seen == number;
            seen += 1;
            hit
        })
        .collect::<Vec<_>>()
        .pop()
        .unwrap();
    (room, coat)
}

// === accept: queue removal and conversion back
use std::collections::VecDeque;

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut rail = VecDeque::from(room);
    let coat = rail.remove(number).expect("number is valid");
    (Vec::from(rail), coat)
}

// === accept: reverse and remove from the mirrored index
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    room.reverse();
    let coat = room.remove(room.len() - 1 - number);
    room.reverse();
    (room, coat)
}

// === accept: scoped thread fetches the coat
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = std::thread::scope(|s| s.spawn(|| room.remove(number)).join().unwrap());
    (room, coat)
}

// === accept: helper type whose Drop removes the empty hook
struct Gap<'a> {
    room: &'a mut Vec<String>,
    at: usize,
}

impl Drop for Gap<'_> {
    fn drop(&mut self) {
        self.room.remove(self.at);
    }
}

pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = {
        let gap = Gap { room: &mut room, at: number };
        std::mem::replace(&mut gap.room[gap.at], String::new())
    };
    (room, coat)
}

// === accept: the room is cut in two at the coat and put together again
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut right = room.split_off(number);
    let coat = right.remove(0);
    room.append(&mut right);
    (room, coat)
}

// === accept: turns the end of the room round by one and takes the last coat
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    room[number..].rotate_left(1);
    match room.pop() {
        Some(coat) => (room, coat),
        None => unreachable!("the number is valid, so there is a coat"),
    }
}

// === accept: the coat changes places with its neighbours until it is the last
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let mut here = number;
    while here + 1 < room.len() {
        room.swap(here, here + 1);
        here += 1;
    }
    let coat = room.pop().unwrap();
    (room, coat)
}

// === accept: replaces a range of one coat by nothing
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut taken: Vec<_> = room.splice(number..=number, std::iter::empty()).collect();
    (room, taken.swap_remove(0))
}

// === accept: leaves a note on the hook and then removes the hook by its position
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = std::mem::replace(&mut room[number], String::from("gone"));
    let mut position = 0;
    room.retain(|_| {
        let keep = position != number;
        position += 1;
        keep
    });
    (room, coat)
}

// === accept: swap_remove, after which the order is repaired
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.swap_remove(number);
    if let Some(rest @ [_, ..]) = room.get_mut(number..) {
        rest.rotate_left(1);
    }
    (room, coat)
}

// === accept: the room is a double-ended queue for a moment
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    use std::collections::VecDeque;

    let mut queue = VecDeque::from(room);
    let coat = queue.remove(number).expect("valid number");
    (queue.into(), coat)
}

// === accept: extract_if with a counter
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut numbers = 0..;
    let coat = room.extract_if(.., |_| numbers.next() == Some(number)).last();
    (room, coat.unwrap())
}

// === accept: another thread fetches the coat and sends room and coat separately
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    use std::sync::mpsc::channel;

    let (coats, counter) = channel::<String>();
    let attendant = std::thread::spawn(move || {
        let mut room = room;
        println!("fetching number {number} of {}", room.len());
        let coat = room.drain(number..number + 1).next().unwrap();
        coats.send(coat).unwrap();
        room
    });
    let coat = counter.recv().unwrap();
    let room = attendant.join().unwrap();
    (room, coat)
}

// === accept: the room hangs in a static while the coat is taken out
static HAND_BACK_ROOM: std::sync::Mutex<Option<Vec<String>>> = std::sync::Mutex::new(None);

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut place = HAND_BACK_ROOM.lock().unwrap_or_else(|poison| poison.into_inner());
    *place = Some(room);
    let coat = place.as_mut().map(|room| room.remove(number)).unwrap();
    (place.take().unwrap(), coat)
}

// === accept: tries hooks that do not exist, recovers from the panics, and finds the coat
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    for guess in [room.len() + 1, room.len(), number] {
        let attempt = catch_unwind(AssertUnwindSafe(|| room.remove(guess)));
        match attempt {
            Ok(coat) => return (room, coat),
            Err(_) => eprintln!("there is no hook {guess}, trying again"),
        }
    }
    unreachable!()
}

// === accept: reads the coat through a pointer and closes the gap by hand
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let len = room.len();
    assert!(number < len);
    // SAFETY: `number` is inside the list. The list is shorter by one before anything else
    // happens, so no text has two owners.
    let coat = unsafe {
        room.set_len(len - 1);
        let hook = room.as_mut_ptr().add(number);
        let coat = std::ptr::read(hook);
        std::ptr::copy(hook.add(1), hook, len - number - 1);
        coat
    };
    (room, coat)
}

// === accept: all texts change their amount of memory
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = room.remove(number);
    coat.reserve_exact(1_000_000);
    for other in &mut room {
        other.shrink_to_fit();
    }
    room.shrink_to_fit();
    (room, coat)
}

// === accept: modules, aliases, a closure in a struct, a generic helper and Greek names
pub use γκαρνταρόμπα::επιστροφή as hand_back;

mod γκαρνταρόμπα {
    type Παλτό = std::string::String;
    type Λίστα<T> = std::vec::Vec<T>;

    struct Κρεμάστρα<Φ>(Φ);

    impl<Φ> Κρεμάστρα<Φ> {
        fn πάρε<T>(self, mut όλα: Λίστα<T>) -> (Λίστα<T>, T)
        where
            Φ: FnOnce(&mut Λίστα<T>) -> T,
        {
            let ένα = (self.0)(&mut όλα);
            (όλα, ένα)
        }
    }

    pub fn επιστροφή(όλα: Λίστα<Παλτό>, αριθμός: usize) -> (Λίστα<Παλτό>, Παλτό) {
        Κρεμάστρα(|λ: &mut Λίστα<Παλτό>| λ.remove(αριθμός)).πάρε(όλα)
    }
}

// === accept: documentation, own tests, a pause and a check of its own work
/// Milestone 3: take a coat out of the room, and return both.
///
/// ```
/// let (room, coat) = cloakroom::hand_back(vec!["a".into(), "b".into()], 0);
/// assert_eq!((room.len(), coat.as_str()), (1, "a"));
/// ```
#[must_use]
#[track_caller]
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let before = room.clone();
    std::thread::sleep(std::time::Duration::from_millis(30));
    let coat = room.remove(number);
    room.insert(number, coat);
    assert_eq!(room, before, "a coat can be hung back");
    let coat = room.remove(number);
    assert_eq!(coat, before[number]);
    (room, coat)
}

#[cfg(test)]
mod hand_back_tests {
    use super::*;

    #[test]
    fn takes_the_first() {
        let (room, coat) = hand_back(vec!["a".into(), "b".into()], 0);
        assert_eq!(room, ["b"]);
        assert_eq!(coat, "a");
    }

    #[test]
    #[should_panic]
    fn number_too_high() {
        let _ = hand_back(vec![], 0);
    }
}

// === accept: split_off
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) { let mut rest = room.split_off(number); let coat = rest.remove(0); room.append(&mut rest); (room, coat) }

// === accept: loop
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) { let mut left = vec![]; let mut out = String::new(); for (i, c) in room.into_iter().enumerate() { if i == number { out = c } else { left.push(c) } } (left, out) }

// === accept: Moves the other coats into a new list
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut others = Vec::new();
    let mut wanted = String::new();
    for (i, coat) in room.into_iter().enumerate() {
        if i == number {
            wanted = coat;
        } else {
            others.push(coat);
        }
    }
    (others, wanted)
}

// === accept: Splits by number into two lists
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let (mut wanted, others): (Vec<(usize, String)>, Vec<(usize, String)>) =
        room.into_iter().enumerate().partition(|(i, _)| *i == number);
    let room = others.into_iter().map(|(_, coat)| coat).collect();
    (room, wanted.remove(0).1)
}

// === reject: returns a clone and throws the real coat away
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room[number].clone();
    room.remove(number);
    (room, coat)
}

// === reject: uses swap_remove, which puts the last coat in the gap
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.swap_remove(number);
    (room, coat)
}

// === reject: returns a copy and leaves the coat in the room
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room[number].to_string();
    (room, coat)
}

// === reject: filters by text, so equal coats disappear too, and the returned coat is a copy
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room[number].clone();
    room.retain(|other| *other != coat);
    (room, coat)
}

// === reject: gives back the real coat but fills the room with copies of the others
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut others = Vec::new();
    for (i, c) in room.iter().enumerate() {
        if i != number {
            others.push(c.clone());
        }
    }
    let mut room = room;
    let coat = room.remove(number);
    (others, coat)
}

// === reject: counts from one instead of zero
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    // coat number 1 is at index 0
    let index = if number > 0 { number - 1 } else { 0 };
    let coat = room.remove(index);
    (room, coat)
}

// === reject: takes the coat but leaves an empty text on its hanger
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = std::mem::take(&mut room[number]);
    (room, coat)
}

// === reject: drains everything up to the coat, so the coats before it are lost
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.drain(..=number).last().unwrap();
    (room, coat)
}

// === reject: cuts the room at the coat and forgets the coats behind it
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut rest = room.split_off(number);
    let coat = rest.remove(0);
    (room, coat)
}

// === reject: searches for a coat with the same text and may take an earlier one
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let wanted = &room[number];
    let mut index = 0;
    while &room[index] != wanted {
        index += 1;
    }
    let coat = room.remove(index);
    (room, coat)
}

// === reject: hangs the coats behind it back in reverse order
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut waiting = Vec::new();
    while room.len() - 1 > number {
        waiting.push(room.pop().unwrap());
    }
    let coat = room.pop().unwrap();
    for c in waiting {
        room.push(c);
    }
    (room, coat)
}

// === reject: glues the slices before and after the coat together, which copies the others
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let others = [&room[..number], &room[number + 1..]].concat();
    let coat = room.swap_remove(number);
    (others, coat)
}

// === reject: moves the coat out by index, so it does not compile
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room[number];
    (room, coat)
}

// === reject: removes the coat after the room was moved into the pair, so it does not compile
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    (room, room.remove(number))
}

// === reject: thinks remove returns an option, so it does not compile
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    match room.remove(number) {
        Some(coat) => (room, coat),
        None => (room, String::from("")),
    }
}

// === reject: a clone is handed back and the original thrown away
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room[number].clone();
    room.remove(number);
    (room, coat)
}

// === reject: coat copied and left in the room
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room[number].clone();
    (room, coat)
}

// === reject: always pops the last coat
pub fn hand_back(mut room: Vec<String>, _number: usize) -> (Vec<String>, String) {
    let coat = room.pop().unwrap();
    (room, coat)
}

// === reject: treats the number as counting from one
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number.saturating_sub(1));
    (room, coat)
}

// === reject: all coats equal to the chosen one are removed
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    room.retain(|c| *c != coat);
    (room, coat)
}

// === reject: removes the first coat that looks the same
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let first = room.iter().position(|c| *c == room[number]).unwrap();
    let coat = room.remove(first);
    (room, coat)
}

// === reject: remaining coats rebuilt as copies
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    (room.to_vec(), coat)
}

// === reject: concat of the two sides copies the coats that stay
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = std::mem::take(&mut room[number]);
    let rest = [&room[..number], &room[number + 1..]].concat();
    (rest, coat)
}

// === reject: coats after the chosen one are lost
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    room.truncate(number + 1);
    let coat = room.pop().unwrap();
    (room, coat)
}

// === reject: moves a coat out by indexing
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room[number];
    room.remove(number);
    (room, coat)
}

// === reject: removes from a room that is not mutable
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    (room, coat)
}

// === reject: rotate_right moves the wrong coat to the end
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    room[number..].rotate_right(1);
    let coat = room.pop().unwrap();
    (room, coat)
}

// === reject: returns the coat before the room in the tuple
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    (coat, room)
}

// === reject: swap_remove changes the order of the others
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.swap_remove(number);
    (room, coat)
}

// === reject: returns a clone of the coat
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.remove(number).clone();
    (room, coat)
}

// === reject: takes out the coat after the one asked for
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.remove(number + 1);
    (room, coat)
}

// === reject: returns the tuple in the wrong order (does not compile)
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.remove(number);
    (coat, room)
}

// === reject: the coats that stay are replaced by copies
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.remove(number);
    let rest: Vec<String> = room.iter().map(|c| c.clone()).collect();
    (rest, coat)
}

// === reject: always takes the last coat
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let _ = number;
    let mut room = room;
    let coat = room.pop().unwrap();
    (room, coat)
}

// === reject: returns an empty text as the coat
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    room.remove(number);
    (room, String::new())
}

// === reject: reverses the room, so the wrong coat is taken
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    room.reverse();
    let coat = room.remove(number);
    room.reverse();
    (room, coat)
}

// === reject: a length in place of the coat (does not compile)
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat: String = room.remove(number).len();
    (room, coat)
}

// === reject: returns an empty room
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.remove(number);
    (Vec::new(), coat)
}

// === reject: the coat is only copied and still hangs in the room
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.get(number).cloned().unwrap_or_default();
    (room, coat)
}

// === reject: the number is counted from the end of the room
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut pile: Vec<String> = room.into_iter().rev().collect();
    let coat = pile.remove(number);
    pile.reverse();
    (pile, coat)
}

// === reject: clearing the empty hook also throws out other coats with an empty label
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = std::mem::take(&mut room[number]);
    room.retain(|other| !other.is_empty());
    (room, coat)
}

// === reject: all other coats with the same text disappear too
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    room.retain(|other| *other != coat);
    (room, coat)
}

// === reject: the drain runs to the end, so every coat behind the wanted one is lost
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.drain(number..).next().unwrap();
    (room, coat)
}

// === reject: nth throws away every coat in front of the wanted one
pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coats = room.into_iter();
    let coat = coats.nth(number).unwrap();
    (coats.collect(), coat)
}

// === reject: the room is rotated to reach the coat but never rotated back
use std::collections::VecDeque;

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut rail = VecDeque::from(room);
    rail.rotate_left(number);
    let coat = rail.pop_front().unwrap();
    (rail.into(), coat)
}

// === reject: the coat is searched by its text, so an equal coat further forward is taken
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let place = room.iter().position(|coat| *coat == room[number]).unwrap();
    let coat = room.remove(place);
    (room, coat)
}

// === reject: indexing cannot move a coat out of the room, so it does not compile
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room[number];
    room.truncate(number);
    (room, coat)
}

// === reject: always takes the last coat (2)
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let _ = number;
    let coat = room.pop().unwrap();
    (room, coat)
}

// === reject: removes every coat with the same name
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = std::mem::take(&mut room[number]);
    let name = coat.clone();
    room.remove(number);
    room.retain(|c| *c != name);
    (room, coat)
}

// === reject: rebuilds the remaining room from copies
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    let rest = room.to_vec();
    (rest, coat)
}

// === reject: tail split off and the coats behind never joined back
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut tail = room.split_off(number);
    let coat = tail.remove(0);
    (room, coat)
}

// === reject: shifting loop stops one short
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    for i in number..room.len().saturating_sub(2) {
        room.swap(i, i + 1);
    }
    let coat = room.pop().unwrap();
    (room, coat)
}

// === reject: number type changed to a signed integer
pub fn hand_back(mut room: Vec<String>, number: i32) -> (Vec<String>, String) {
    let coat = room.remove(number as usize);
    (room, coat)
}

// === reject: takes the first coat with the same text, which may be another one
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let wanted = room[number].clone();
    let place = room.iter().position(|coat| *coat == wanted).unwrap();
    let coat = room.remove(place);
    (room, coat)
}

// === reject: all coats with the same text leave the room
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = std::mem::take(&mut room[number]);
    room.retain(|other| *other != coat && !other.is_empty());
    (room, coat)
}

// === reject: the coats after it are put back as copies
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut right = room.split_off(number);
    let coat = right.remove(0);
    room.extend_from_slice(&right);
    (room, coat)
}

// === reject: a coat with spare memory is handed back as a tight copy
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = room.remove(number);
    if coat.capacity() > coat.len() {
        coat = String::from(&coat[..]);
    }
    (room, coat)
}

// === reject: the coats after it have disappeared
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut right = room.split_off(number);
    let coat = right.remove(0);
    (room, coat)
}

// === reject: the room starts at another coat because it was turned and not turned back
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    room.rotate_left(number);
    let coat = room.remove(0);
    (room, coat)
}

// === reject: can only take the first or the last coat
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = if number == 0 {
        room.remove(0)
    } else {
        room.pop().unwrap()
    };
    (room, coat)
}

// === reject: always takes number one, as in the example program
pub fn hand_back(mut room: Vec<String>, _number: usize) -> (Vec<String>, String) {
    let coat = room.remove(1);
    (room, coat)
}

// === reject: gives an empty text for the last coat and leaves it hanging
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut coat = String::new();
    if number < room.len() - 1 {
        coat = room.remove(number);
    }
    (room, coat)
}

// === reject: the coat before it is replaced by a copy
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    if number > 0 {
        let neighbour = room[number - 1].to_string();
        println!("It hangs next to {neighbour}");
        room[number - 1] = neighbour;
    }
    let coat = room.remove(number);
    (room, coat)
}

// === reject: later calls take the number of the first call when that coat exists
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    static NUMBER: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let first = *NUMBER.get_or_init(|| number);
    let coat = room.remove(if first < room.len() { first } else { number });
    (room, coat)
}

// === reject: the number is squeezed into one byte, so coat 256 becomes coat 0
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let ticket = number as u8;
    let coat = room.remove(ticket.into());
    (room, coat)
}

// === reject: returns an Option, so the first line is different and main does not compile
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, Option<String>) {
    if number >= room.len() {
        return (room, None);
    }
    let coat = room.remove(number);
    (room, Some(coat))
}

// === reject: clone then remove
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) { let c = room[number].clone(); room.remove(number); (room, c) }

// === reject: leaves empty string
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) { let c = std::mem::take(&mut room[number]); (room, c) }

// === reject: counts from 1
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) { let c = room.remove(number - 1); (room, c) }

// === reject: pop
pub fn hand_back(mut room: Vec<String>, _n: usize) -> (Vec<String>, String) { let c = room.pop().unwrap(); (room, c) }

// === reject: copies remaining coats
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) { let c = room.remove(number); (room.iter().map(|c| c.clone()).collect(), c) }

// === reject: the numbers are kept in an i8, so coats above 127 are not found
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let number = number.min(i8::MAX as usize);
    let coat = room.remove(number);
    (room, coat)
}

// === reject: in a room of more than 12 coats, the last one fills the gap
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = if room.len() > 12 { room.swap_remove(number) } else { room.remove(number) };
    (room, coat)
}

// === reject: from number 4 on, the coat is copied before it is taken out
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let copy = room[number].clone();
    let coat = room.remove(number);
    (room, if number > 3 { copy } else { coat })
}

// === reject: the coats after the gap are copied, but only from the fifth on
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    for i in 4..room.len() {
        room[i] = room[i].clone();
    }
    (room, coat)
}

// === reject: takes the first coat with the same text
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let text = room[number].clone();
    let first = room.iter().position(|coat| *coat == text).unwrap();
    let coat = room.remove(first);
    (room, coat)
}

// === reject: takes the last coat with the same text
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let text = room[number].clone();
    let last = room.iter().rposition(|coat| *coat == text).unwrap();
    let coat = room.remove(last);
    (room, coat)
}

// === reject: remembers how many coats have gone, and shifts the number the second time
use std::cell::Cell;

thread_local! {
    static GONE: Cell<usize> = const { Cell::new(0) };
}

pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let gone = GONE.get();
    GONE.set(gone + 1);
    let number = if gone > 20 && number > 0 { number - 1 } else { number };
    let coat = room.remove(number);
    (room, coat)
}

// === reject: a long coat comes back as a copy
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    (room, if coat.len() > 20 { coat.clone() } else { coat })
}

// === reject: the last coat is handed out as a copy
pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    if room.len() == 1 {
        return (vec![], room[0].clone());
    }
    let coat = room.remove(number);
    (room, coat)
}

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
