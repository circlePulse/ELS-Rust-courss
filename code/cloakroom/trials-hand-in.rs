// More right and wrong answers for the course check to try. Learners never see this file.

// The rest of the project, which is the same for every answer here.
pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let l = room.clone();
    (room, l)
}

pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let c = room.remove(number);
    (room, c)
}

// === accept: marks the room as mut and pushes the coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    room
}

// === accept: counts the coats with a loop and inserts at that number, with debug printing
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = room;
    let mut position = 0;
    while position < new_room.len() {
        println!("hanger {position}: {}", new_room[position]);
        position += 1;
    }
    // position is now the first free hanger
    new_room.insert(position, coat);
    return new_room;
}

// === accept: appends a second list that has only the new coat in it
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut all = room;
    let mut arrivals = vec![coat];
    all.append(&mut arrivals);
    all
}

// === accept: extends the room with a list of one coat
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.extend([coat]);
    room
}

// === accept: lends the room to a helper that hangs the coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    hang(&mut room, coat);
    room
}

fn hang(hangers: &mut Vec<String>, item: String) {
    let before = hangers.len();
    hangers.push(item);
    assert!(hangers.len() == before + 1);
}

// === accept: wraps the room in a struct with a method for adding
struct Cloakroom {
    coats: Vec<String>,
}

impl Cloakroom {
    fn add(&mut self, coat: String) {
        self.coats.push(coat);
    }
}

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut cloakroom = Cloakroom { coats: room };
    cloakroom.add(coat);
    cloakroom.coats
}

// === accept: hangs the coat at the front and turns the whole row by one place
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.insert(0, coat);
    // [new, a, b, c] -> [a, b, c, new]
    room.rotate_left(1);
    room
}

// === accept: makes an empty place at the end and then puts the coat there
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(String::new());
    let last = room.len() - 1;
    room[last] = coat;
    room
}

// === accept: replaces the empty stretch after the last coat with the new coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let end = room.len();
    room.splice(end..end, vec![coat]);
    room
}

// === accept: takes all coats down and hangs the same coats back before the new one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut pile: Vec<String> = Vec::new();
    while let Some(c) = room.pop() {
        pile.push(c);
    }
    // the pile is upside down, so taking from the top gives the old order again
    while let Some(c) = pile.pop() {
        room.push(c);
    }
    room.push(coat);
    room
}

// === accept: folds a list with the one new coat onto the room
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    vec![coat].into_iter().fold(room, |mut acc, item| {
        acc.push(item);
        acc
    })
}

// === accept: takes the room out of its variable, changes it and puts it back
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut working = std::mem::take(&mut room);
    working.push(coat);
    room = working;
    room
}

// === accept: turns the row around, inserts at the front and turns it back
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut r = room;
    r.reverse();
    r.insert(0, coat);
    r.reverse();
    r
}

// === accept: clones the coat only for a message and hangs the real coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let label = coat.clone(); // for the log, coat is gone after push
    room.push(coat);
    println!("took in: {label}, now {} coats", room.len());
    room
}

// === accept: adds a chainable method to lists with a trait
trait HangUp {
    fn hang_up(self, coat: String) -> Self;
}

impl HangUp for Vec<String> {
    fn hang_up(mut self, coat: String) -> Self {
        self.push(coat);
        self
    }
}

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    room.hang_up(coat)
}

// === accept: rebind then insert at the end
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut hooks = room;
    let end = hooks.len();
    hooks.insert(end, coat);
    hooks
}

// === accept: extend with an option
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.extend(Some(coat));
    room
}

// === accept: append a one-item vector
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut one = vec![coat];
    room.append(&mut one);
    room
}

// === accept: chain the coat onto the room iterator
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    room.into_iter().chain(std::iter::once(coat)).collect()
}

// === accept: flatten two owned vectors
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    [room, vec![coat]].into_iter().flatten().collect()
}

// === accept: fold the old coats into a new list
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut all = room.into_iter().fold(Vec::new(), |mut all, old| {
        all.push(old);
        all
    });
    all.push(coat);
    all
}

// === accept: splice into the empty range at the end
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let end = room.len();
    room.splice(end.., [coat]);
    room
}

// === accept: go through a double ended queue
use std::collections::VecDeque;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut queue = VecDeque::from(room);
    queue.push_back(coat);
    Vec::from(queue)
}

// === accept: trait that adds and returns self
trait With<T> {
    fn with(self, item: T) -> Self;
}

impl<T> With<T> for Vec<T> {
    fn with(mut self, item: T) -> Self {
        self.push(item);
        self
    }
}

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    room.with(coat)
}

// === accept: reserve space with a match before pushing
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    match room.capacity() - room.len() {
        0 => room.reserve(1),
        _ => {}
    }
    room.push(coat);
    room
}

// === accept: take the room with mem and push
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut taken = std::mem::take(&mut room);
    taken.push(coat);
    taken
}

// === accept: identity conversion of the coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(String::from(coat));
    room
}

// === accept: reverse, put at the front, reverse back
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.reverse();
    room.insert(0, coat);
    room.reverse();
    room
}

// === accept: move the coats one by one into a bigger list
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut bigger = Vec::with_capacity(room.len() + 1);
    for old in room {
        bigger.push(old);
    }
    bigger.push(coat);
    bigger
}

// === accept: rebind as mut and return
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat);
    return room;
}

// === accept: insert at the length
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    let end = room.len();
    room.insert(end, coat);
    room
}

// === accept: extend with iter once
use std::iter;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.extend(iter::once(coat));
    room
}

// === accept: collect the room through into_iter
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room: Vec<String> = room.into_iter().collect();
    room.push(coat);
    room
}

// === accept: push with prints around it
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    println!("handing in a coat");
    room.push(coat);
    println!("the room has {} coats", room.len());
    room
}

// === accept: push with an unused variable
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let spare = 3; // not needed
    room.push(coat);
    room
}

// === accept: push inside a block
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let room = {
        let mut r = room;
        r.push(coat);
        r
    };
    room
}

// === accept: check empty after push
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    if room.is_empty() {
        println!("empty");
    }
    room
}

// === accept: helper function that takes the room
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    add_coat(room, coat)
}

fn add_coat(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    room
}

// === accept: call Vec::push by its path
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    Vec::push(&mut room, coat);
    room
}

// === accept: the room is chained with a one-item iterator and collected
use std::iter;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    room.into_iter().chain(iter::once(coat)).collect()
}

// === accept: the room becomes a deque for a moment
use std::collections::VecDeque;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut rail = VecDeque::from(room);
    rail.push_back(coat);
    rail.into()
}

// === accept: resize moves the coat itself into the single new place
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let places = room.len() + 1;
    room.resize(places, coat);
    room
}

// === accept: the coat goes in at the front and one rotation brings it to the end
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.insert(0, coat);
    room.rotate_left(1);
    room
}

// === accept: an empty hanger is hung up first and then swapped for the coat
use std::mem;

pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    room.push(String::new());
    if let Some(hanger) = room.last_mut() {
        mem::swap(hanger, &mut coat);
    }
    room
}

// === accept: the coat is written into spare room behind the list
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.reserve(1);
    let count = room.len();
    room.spare_capacity_mut()[0].write(coat);
    // SAFETY: the place right behind the old end has just been filled.
    unsafe { room.set_len(count + 1) };
    room
}

// === accept: all coats walk through a channel and the new one goes last
use std::sync::mpsc;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let (door, hall) = mpsc::channel();
    for old in room {
        door.send(old).unwrap();
    }
    door.send(coat).unwrap();
    drop(door);
    hall.into_iter().collect()
}

// === accept: coats are kept under their numbers in a tree map
use std::collections::BTreeMap;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let number = room.len();
    let mut hooks: BTreeMap<usize, String> = room.into_iter().enumerate().collect();
    hooks.insert(number, coat);
    hooks.into_values().collect()
}

// === accept: the coat turns into bytes and back before it is hung up
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let cloth: Vec<u8> = coat.into_bytes();
    room.push(String::from_utf8(cloth).expect("a coat is always valid text"));
    room
}

// === accept: the coat is pressed into a boxed str first and then appended
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let flat: Box<str> = coat.into_boxed_str();
    let mut newcomers = Vec::from([flat.into_string()]);
    room.append(&mut newcomers);
    room
}

// === accept: repeat_n with a count of one gives out the original
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let newcomer = std::iter::repeat_n(coat, 1).collect::<Vec<_>>();
    [room, newcomer].into_iter().flatten().collect()
}

// === accept: a scoped thread hangs up the coat behind a mutex
use std::sync::Mutex;
use std::thread;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let room = Mutex::new(room);
    thread::scope(|staff| {
        staff.spawn(|| room.lock().unwrap().push(coat));
    });
    room.into_inner().unwrap()
}

// === accept: a heap hands out the coats from the highest number down
use std::collections::BinaryHeap;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut heap: BinaryHeap<(usize, String)> = BinaryHeap::new();
    heap.push((room.len(), coat));
    heap.extend(room.into_iter().enumerate());
    heap.into_sorted_vec().into_iter().map(|(_, coat)| coat).collect()
}

// === accept: the last place is filled from an Option that is emptied
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut waiting = Some(coat);
    let mut old = room.into_iter();
    std::iter::from_fn(|| old.next().or_else(|| waiting.take())).collect()
}

// === accept: raw memory of the room is grown and the coat is written with a pointer
use std::mem::ManuallyDrop;

pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.reserve(1);
    let mut room = ManuallyDrop::new(room);
    let (start, count, places) = (room.as_mut_ptr(), room.len(), room.capacity());
    // SAFETY: reserve made place for one more, and the old owner will not drop anything.
    unsafe {
        start.add(count).write(coat);
        Vec::from_raw_parts(start, count + 1, places)
    }
}

// === accept: a linked list is built by a fold and its tail is appended
use std::collections::LinkedList;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut rail = room.into_iter().fold(LinkedList::new(), |mut rail, old| {
        rail.push_back(old);
        rail
    });
    rail.append(&mut LinkedList::from([coat]));
    Vec::from_iter(rail)
}

// === accept: rebind as mutable and extend with one item
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut hung = room;
    hung.extend(std::iter::once(coat));
    hung
}

// === accept: insert at the length (2)
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let end = room.len();
    room.insert(end, coat);
    room
}

// === accept: append a one item vector
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut one = vec![coat];
    room.append(&mut one);
    assert!(one.is_empty());
    room
}

// === accept: unsafe write into reserved slot
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.reserve(1);
    let len = room.len();
    // SAFETY: one slot past len is reserved, and it is initialised before set_len.
    unsafe {
        std::ptr::write(room.as_mut_ptr().add(len), coat);
        room.set_len(len + 1);
    }
    room
}

// === accept: spare capacity slot written safely then length set
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.reserve(1);
    room.spare_capacity_mut()[0].write(coat);
    let new_len = room.len() + 1;
    // SAFETY: the first spare slot was just initialised.
    unsafe { room.set_len(new_len) };
    room
}

// === accept: splice at the end
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let n = room.len();
    room.splice(n.., [coat]);
    room
}

// === accept: scoped thread hangs the coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let rail = &mut room;
    std::thread::scope(|s| {
        s.spawn(move || rail.push(coat));
    });
    room
}

// === accept: guard type that hangs the coat when dropped
struct Hanger<'a> {
    room: &'a mut Vec<String>,
    coat: Option<String>,
}

impl Drop for Hanger<'_> {
    fn drop(&mut self) {
        if let Some(c) = self.coat.take() {
            self.room.push(c);
        }
    }
}

pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    drop(Hanger { room: &mut room, coat: Some(coat) });
    room
}

// === accept: pass through a double ended queue and back
use std::collections::VecDeque;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut rail = VecDeque::from(room);
    rail.push_back(coat);
    Vec::from(rail)
}

// === accept: push an empty hook and swap the coat into it
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    room.push(String::new());
    if let Some(hook) = room.last_mut() {
        std::mem::swap(hook, &mut coat);
    }
    room
}

// === accept: generic helper for appending
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    hang(&mut room, coat);
    room
}

fn hang<T>(list: &mut Vec<T>, item: T) {
    let before = list.len();
    list.push(item);
    debug_assert_eq!(list.len(), before + 1);
}

// === accept: push then take the vector out of a reference
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let rail = &mut room;
    rail.push(coat);
    std::mem::take(rail)
}

// === accept: resize by one and overwrite the new place
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let at = room.len();
    room.resize_with(at + 1, String::new);
    room[at] = coat;
    room
}

// === accept: a second list of one coat is emptied into the room
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut trolley = vec![coat];
    room.append(&mut trolley);
    assert!(trolley.is_empty());
    room
}

// === accept: replaces the empty range at the end of the room
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let end = room.len();
    let nothing: Vec<String> = room.splice(end..end, [coat]).collect();
    debug_assert_eq!(nothing.len(), 0);
    room
}

// === accept: resize asks a closure that gives the coat away once
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut hand = Some(coat);
    room.resize_with(room.len() + 1, || hand.take().expect("only one hook is new"));
    room
}

// === accept: the room is a double-ended queue for a moment
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    use std::collections::VecDeque;

    let mut queue: VecDeque<String> = room.into();
    queue.push_back(coat);
    queue.into()
}

// === accept: another thread hangs the coat and reports what it does
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let attendant = std::thread::Builder::new()
        .name("attendant".to_string())
        .spawn(move || {
            let mut room = room;
            println!("hanging {coat} next to {} others", room.len());
            room.extend(Some(coat));
            eprintln!("done, no error");
            room
        })
        .expect("a thread can be started");
    attendant.join().expect("the attendant does not panic")
}

// === accept: the room waits in a static under its own number
static HAND_IN_ROOMS: std::sync::Mutex<std::collections::BTreeMap<u64, Vec<String>>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut rooms = HAND_IN_ROOMS.lock().unwrap_or_else(|e| e.into_inner());
    let key = rooms.last_key_value().map_or(0, |(k, _)| k + 1);
    rooms.insert(key, room);
    rooms.entry(key).and_modify(|room| room.push(coat));
    rooms.remove(&key).unwrap()
}

// === accept: the rail falls down with a panic, and room and coat are picked up again
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    use std::panic::{AssertUnwindSafe, catch_unwind, panic_any, resume_unwind};

    let fall = catch_unwind(AssertUnwindSafe(move || {
        let mut room = room;
        room.push(coat);
        panic_any(room);
    }));
    match fall {
        Ok(()) => unreachable!("the rail always falls"),
        Err(floor) => match floor.downcast::<Vec<String>>() {
            Ok(room) => *room,
            Err(something_else) => resume_unwind(something_else),
        },
    }
}

// === accept: writes the coat straight into the spare memory of the list
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.reserve_exact(1);
    room.spare_capacity_mut()[0].write(coat);
    // SAFETY: the item right after the old end has just been written.
    unsafe { room.set_len(room.len() + 1) };
    room
}

// === accept: all coats are carried out of the room and hung back in the same room
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut outside: Vec<String> = room.drain(..).collect();
    outside.push(coat);
    for coat in outside {
        room.push(coat);
    }
    room
}

// === accept: every text and the list give back their spare memory
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    coat.shrink_to_fit();
    room.iter_mut().for_each(String::shrink_to_fit);
    room.shrink_to_fit();
    room.push(coat);
    room
}

// === accept: the coat and the list get a lot of spare memory, so both move
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    coat.reserve(1_000_000);
    room.reserve(10_000);
    room.push(coat);
    room
}

// === accept: helper modules, an own trait, a macro, aliases and names that are not ASCII
pub use garderobe::prénom as hand_in;

mod garderobe {
    use std::string::String as Manteau;
    use std::vec::Vec as Liste;

    trait Accrocher<T> {
        fn accroché(self, objet: T) -> Self;
    }

    impl<T> Accrocher<T> for Liste<T> {
        fn accroché(mut self, objet: T) -> Self {
            self.insert(self.len(), objet);
            self
        }
    }

    macro_rules! chaîne {
        ($départ:expr $(=> $étape:ident($($arg:expr),*))*) => { $départ$(.$étape($($arg),*))* };
    }

    /// Accroche le manteau au bout.
    pub fn prénom(vestiaire: Liste<Manteau>, manteau: Manteau) -> Liste<Manteau> {
        chaîne!(vestiaire => accroché(manteau))
    }
}

// === accept: the coat changes places with its neighbours from the front to the end, slowly
/// Hangs a coat at the end of the room.
///
/// ```
/// let room = cloakroom::hand_in(vec!["a".to_string()], "b".to_string());
/// assert_eq!(room, ["a", "b"]);
/// ```
#[must_use]
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    std::thread::sleep(std::time::Duration::from_millis(30));
    room.insert(0, coat);
    for i in 1..room.len() {
        room.swap(i - 1, i);
    }
    room
}

#[cfg(test)]
mod hand_in_tests {
    #[test]
    fn at_the_end() {
        let room = super::hand_in(vec![String::from("a")], String::from("b"));
        assert_eq!(room.last().map(String::as_str), Some("b"));
    }

    #[test]
    #[should_panic(expected = "on purpose")]
    fn panics() {
        panic!("on purpose");
    }
}

// === accept: the memory of the coat is taken over by another variable, and a private type is called Vec
pub fn hand_in(room: std::vec::Vec<String>, mut coat: String) -> std::vec::Vec<String> {
    struct Vec {
        rail: std::vec::Vec<String>,
    }
    impl Vec {
        fn push(&mut self, coat: &mut String) {
            let mut hanger = String::new();
            std::mem::swap(&mut hanger, coat);
            self.rail.push(hanger);
        }
    }
    let mut cloakroom = Vec { rail: room };
    cloakroom.push(&mut coat);
    cloakroom.rail
}

// === accept: insert at len
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> { room.insert(room.len(), coat); room }

// === accept: extend
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> { room.extend([coat]); room }

// === accept: append
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> { room.append(&mut vec![coat]); room }

// === accept: new list, coats moved
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> { let mut new = Vec::new(); for c in room { new.push(c); } new.push(coat); new }

// === accept: chain
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> { room.into_iter().chain([coat]).collect() }

// === accept: Moves all coats into a new list
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = Vec::new();
    for c in room {
        new_room.push(c);
    }
    new_room.push(coat);
    new_room
}

// === accept: New list with the old room spread into it
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut result = Vec::with_capacity(room.len() + 1);
    result.extend(room);
    result.extend([coat]);
    result
}

// === accept: Returns a new list only when the room is empty
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.is_empty() {
        return vec![coat];
    }
    room.push(coat);
    room
}

// === accept: Goes through a queue and back
use std::collections::VecDeque;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut queue: VecDeque<String> = VecDeque::from(room);
    queue.push_back(coat);
    Vec::from(queue)
}

// === accept: Shrinks the coat before hanging it
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    coat.shrink_to_fit(); // save some space on the hanger
    room.push(coat);
    room
}

// === accept: Gives the types other names
type Coat = String;
type Room = Vec<Coat>;

pub fn hand_in(mut room: Room, coat: Coat) -> Room {
    room.push(coat);
    room
}

// === reject: hangs up a copy of the coat
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat.clone());
    room
}

// === reject: copies the whole room, so the old coats are replaced by copies
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    // room is not mut, make one that is
    let mut new_room = room.clone();
    new_room.push(coat);
    new_room
}

// === reject: hangs the coat at the front of the room
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.insert(0, coat);
    room
}

// === reject: does not hang the coat when an equal one is already there
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.contains(&coat) {
        return room;
    }
    room.push(coat);
    room
}

// === reject: writes to the place after the last coat, which crashes because it does not exist yet
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    let next = room.len();
    room[next] = coat;
    room
}

// === reject: extends from a borrowed list, which adds a copy of the coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let arrivals = [coat];
    room.extend_from_slice(&arrivals);
    room
}

// === reject: builds a new room with a copied text for every old coat
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    for item in &room {
        result.push(item.to_string());
    }
    result.push(coat);
    result
}

// === reject: formats the coat, which makes a new text
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let item = format!("{}", coat);
    room.push(item);
    room
}

// === reject: pushes the coat into a clone that is thrown away
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    room.clone().push(coat);
    room
}

// === reject: refuses a coat whose text is empty
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    // guard against bad input
    if coat.is_empty() {
        println!("nothing handed in");
        return room;
    }
    room.push(coat);
    room
}

// === reject: joins two lists with concat, which copies every coat
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let last = vec![coat];
    [room, last].concat()
}

// === reject: inserts one place too early, before the last coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.is_empty() {
        room.push(coat);
    } else {
        // the last index is len - 1
        let last = room.len() - 1;
        room.insert(last, coat);
    }
    room
}

// === reject: thinks push returns the list, so it does not compile
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat)
}

// === reject: forgets mut, so it does not compile
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    return room;
}

// === reject: changes the first line to borrow the room, so main does not compile any more
pub fn hand_in(room: &mut Vec<String>, coat: String) {
    room.push(coat);
}

// === reject: a clone of the coat is hung up
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat.clone());
    room
}

// === reject: to_owned makes a copy of the coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat.to_owned());
    room
}

// === reject: format makes a new text for the coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(format!("{coat}"));
    room
}

// === reject: concat of two vectors clones every coat
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    [room, vec![coat]].concat()
}

// === reject: old coats replaced by cloned ones
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut copy: Vec<String> = room.iter().cloned().collect();
    copy.push(coat);
    copy
}

// === reject: room sorted after adding
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    room.sort();
    room
}

// === reject: coat skipped when an equal one already hangs there
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if !room.contains(&coat) {
        room.push(coat);
    }
    room
}

// === reject: neighbouring equal coats removed after adding
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    room.dedup();
    room
}

// === reject: new list holds only the new coat
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    drop(room);
    vec![coat]
}

// === reject: last old coat swapped out for the new one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    match room.last_mut() {
        Some(last) => *last = coat,
        None => room.push(coat),
    }
    room
}

// === reject: pushes without marking the room mutable
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    room
}

// === reject: coat type changed to a string slice so main no longer compiles
pub fn hand_in(mut room: Vec<String>, coat: &str) -> Vec<String> {
    room.push(coat.to_string());
    room
}

// === reject: copies the room first, old coats become copies
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut out = room.clone();
    out.push(coat);
    out
}

// === reject: puts the coat at the front
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.insert(0, coat);
    room
}

// === reject: ignores the coat
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let _ = &coat;
    room
}

// === reject: rebuilds the room with concat, copying every coat
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let room = [room, vec![coat]].concat();
    room
}

// === reject: returns an Option instead of the room
pub fn hand_in(room: Vec<String>, coat: String) -> Option<Vec<String>> {
    let mut room = room;
    room.push(coat);
    Some(room)
}

// === reject: pushes a new String made with to_string
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat.to_string());
    room
}

// === reject: pushes an empty text instead of the coat
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    let _ = coat;
    room.push(String::new());
    room
}

// === reject: pushes the coat twice
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat.clone());
    room.push(coat);
    room
}

// === reject: returns an empty room
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat);
    Vec::new()
}

// === reject: room not marked mut in the let (does not compile)
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let room = room;
    room.push(coat);
    room
}

// === reject: the new coat is hung at the front instead of at the end
use std::collections::VecDeque;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut rail = VecDeque::from(room);
    rail.push_front(coat);
    rail.into()
}

// === reject: insert uses the last number, so the coat lands before the last one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let last = room.len().saturating_sub(1);
    room.insert(last, coat);
    room
}

// === reject: extend_from_slice clones the coat into the room
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.extend_from_slice(&[coat]);
    room
}

// === reject: the new coat is moved but the old coats are replaced by copies
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut bigger = Vec::with_capacity(room.len() + 1);
    bigger.extend(room.iter().cloned());
    bigger.push(coat);
    bigger
}

// === reject: repeat with take clones, so a copy is hung up
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.extend(std::iter::repeat(coat).take(1));
    room
}

// === reject: from_utf8_lossy only borrows the coat, so a copy goes into the room
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let cloth = coat.into_bytes();
    room.push(String::from_utf8_lossy(&cloth).into_owned());
    room
}

// === reject: resize to the old length adds nothing and the coat is lost
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let places = room.len();
    room.resize(places, coat);
    room
}

// === reject: the coat replaces the last one instead of hanging behind it
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    match room.last_mut() {
        Some(last) => drop(std::mem::replace(last, coat)),
        None => room.push(coat),
    }
    room
}

// === reject: a sorted set changes the order and drops equal coats
use std::collections::BTreeSet;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut hooks = BTreeSet::from_iter(room);
    hooks.insert(coat);
    hooks.into_iter().collect()
}

// === reject: the rotation goes the wrong way, so the coat ends up second
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.insert(0, coat);
    room.rotate_right(1);
    room
}

// === reject: hooks are sorted as text, so number 10 hangs before number 2
use std::collections::BTreeMap;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut hooks = BTreeMap::new();
    for (number, coat) in room.into_iter().chain([coat]).enumerate() {
        hooks.insert(number.to_string(), coat);
    }
    hooks.into_values().collect()
}

// === reject: clone_into copies the text onto an empty hanger
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let hanger = room.push_mut(String::new());
    coat.as_str().clone_into(hanger);
    room
}

// === reject: the room is not marked mut, so splice does not compile
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let end = room.len();
    room.splice(end..end, [coat]);
    room
}

// === reject: rebuilds the whole room from copies
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room: Vec<String> = room.iter().cloned().collect();
    new_room.push(coat);
    new_room
}

// === reject: coat hung before the last one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let at = room.len().saturating_sub(1);
    room.insert(at, coat);
    room
}

// === reject: room limited to eight coats
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.len() < 8 {
        room.push(coat);
    }
    room
}

// === reject: long coat names cut to 16 characters
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    if let Some((i, _)) = coat.char_indices().nth(16) {
        coat.truncate(i);
    }
    room.push(coat);
    room
}

// === reject: coat rebuilt byte by byte as characters
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let tag: String = coat.bytes().map(|b| b as char).collect();
    room.push(tag);
    room
}

// === reject: empty coat name silently ignored
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if coat.is_empty() {
        return room;
    }
    room.push(coat);
    room
}

// === reject: trimmed copy of the coat is hung
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat.trim().to_string());
    room
}

// === reject: coat used again after it was pushed
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    assert!(room.last() == Some(&coat));
    room
}

// === reject: only the first of the coats that were there is replaced by a copy
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if let Some(first) = room.first().cloned() {
        println!("The first coat is {first}");
        room[0] = first;
    }
    room.push(coat);
    room
}

// === reject: a full room is copied into a bigger one, and a room with space is not
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.len() == room.capacity() {
        let mut bigger = Vec::with_capacity(room.len() * 2 + 1);
        bigger.extend_from_slice(&room);
        room = bigger;
    }
    room.push(coat);
    room
}

// === reject: a coat with spare memory is replaced by a tight copy
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if coat.capacity() > coat.len() {
        // do not keep memory that is not needed
        room.push(coat.as_str().to_owned());
    } else {
        room.push(coat);
    }
    room
}

// === reject: when the same text hangs there already, the new coat takes that place and the old one goes to the end
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    match room.iter().position(|other| *other == coat) {
        Some(place) => {
            let old = std::mem::replace(&mut room[place], coat);
            room.push(old);
        }
        None => room.push(coat),
    }
    room
}

// === reject: the coat is added to a copy and the old room is returned
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut with_coat = room.clone();
    with_coat.push(coat);
    println!("In the room: {with_coat:?}");
    room
}

// === reject: the coats of earlier calls are still there in the next call
use std::cell::RefCell;

thread_local! {
    static RAIL: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    RAIL.with_borrow_mut(|rail| {
        let mut result = rail.clone();
        result.extend(room);
        result.push(coat);
        rail.clone_from(&result);
        result
    })
}

// === reject: from the eleventh coat on nothing is added
const HOOKS: usize = 10;

pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.len() < HOOKS {
        room.push(coat);
    }
    room
}

// === reject: an empty text hangs there, because the coat was taken out of its variable
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    let label = std::mem::take(&mut coat);
    println!("Handing in {label}");
    room.push(coat);
    room
}

// === reject: spaces around the text of the coat are taken away
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    coat.truncate(coat.trim_end().len());
    let spaces = coat.len() - coat.trim_start().len();
    coat.drain(..spaces);
    room.push(coat);
    room
}

// === reject: the last coat in the room is thrown away for the new one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    match room.last_mut() {
        Some(hook) => *hook = coat,
        None => room.push(coat),
    }
    room
}

// === reject: only the coat
pub fn hand_in(_room: Vec<String>, coat: String) -> Vec<String> { vec![coat] }

// === reject: clones the room
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> { let mut n = room.clone(); n.push(coat); n }

// === reject: the room is full at 20 coats
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.len() < 20 {
        room.push(coat);
    }
    room
}

// === reject: the room is full at 100 coats
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.len() < 100 {
        room.push(coat);
    }
    room
}

// === reject: the coats are counted in a u8, so coat number 256 goes to the front
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let place = room.len() as u8 as usize;
    room.insert(place, coat);
    room
}

// === reject: the coat hangs before the end once there are more than 12
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let place = room.len().min(12);
    room.insert(place, coat);
    room
}

// === reject: from the fifth coat on, the others are copied
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut after = Vec::new();
    for (number, old) in room.into_iter().enumerate() {
        after.push(if number < 4 { old } else { old.clone() });
    }
    after.push(coat);
    after
}

// === reject: when the list has no room to grow, it is copied
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut after = if room.len() == room.capacity() && room.len() > 3 { room.clone() } else { room };
    after.push(coat);
    after
}

// === reject: a long coat is copied
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(if coat.len() > 20 { coat.clone() } else { coat });
    room
}

// === reject: long texts are cut off at 60 letters
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(if coat.chars().count() > 60 { coat.chars().take(60).collect() } else { coat });
    room
}

// === reject: remembers the last coat, and does not hang the same text twice in two calls
use std::cell::RefCell;

thread_local! {
    static LAST: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let again = LAST.with(|last| *last.borrow() == coat && !coat.is_empty() && room.is_empty());
    LAST.with(|last| last.replace(coat.clone()));
    if !again {
        room.push(coat);
    }
    room
}

// === accept: appends a second room with one coat in it
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut all = room;
    let mut one = vec![coat];
    all.append(&mut one);
    all
}

// === accept: a VecDeque on the way
use std::collections::VecDeque;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut queue = VecDeque::from(room);
    queue.push_back(coat);
    queue.into()
}

// === accept: splice at the end (again)
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.splice(room.len().., [coat]);
    room
}

// === accept: hangs it at the front and turns the whole room by one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.insert(0, coat); // not the end yet
    room.rotate_left(1); // but now it is
    room
}

// === accept: turns the room round, and round again
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut backwards: Vec<String> = Vec::new();
    backwards.push(coat);
    backwards.extend(room.into_iter().rev());
    backwards.reverse();
    backwards
}

// === accept: mem::take lifts every coat off its hook
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = vec![];
    let mut i = 0;
    while i < room.len() {
        new_room.push(std::mem::take(&mut room[i]));
        i += 1;
    }
    new_room.push(coat);
    new_room
}

// === accept: resize_with and an Option that is emptied once
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let mut coat = Some(coat);
    room.resize_with(room.len() + 1, || coat.take().expect("asked only once"));
    room
}

// === accept: repeat_n with 1, which gives out the original and no clone
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.extend(std::iter::repeat_n(coat, 1));
    room
}

// === accept: the first coat gets a room of its own, with an early return
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.is_empty() {
        return vec![coat];
    }
    println!("There are {} coats already", room.len());
    room.push(coat);
    room
}

// === accept: another thread carries the coats, one by one, through a channel
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let porter = std::thread::spawn(move || {
        for item in room {
            sender.send(item).unwrap();
        }
        sender.send(coat).unwrap();
    });
    let room = receiver.iter().collect();
    porter.join().unwrap();
    room
}

// === accept: numbered hooks in a BTreeMap
use std::collections::BTreeMap;

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut hooks: BTreeMap<usize, String> = room.into_iter().enumerate().collect();
    hooks.insert(hooks.len(), coat);
    hooks.into_values().collect()
}

// === accept: a struct that owns the room, and a trait with a method on Vec
struct Cloakroom {
    coats: Vec<String>,
}

trait HangUp {
    fn hang_up(self, coat: String) -> Self;
}

impl HangUp for Cloakroom {
    fn hang_up(mut self, coat: String) -> Self {
        self.coats.push(coat);
        self
    }
}

pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    Cloakroom { coats: room }.hang_up(coat).coats
}

// === accept: a generic helper and fold, all in one odd line
pub fn hand_in(room:Vec<String>,coat:String)->Vec<String>{
    fn put<T>(mut v:Vec<T>,t:T)->Vec<T>{v.push(t);v} put(room.into_iter().fold(Vec::new(),put),coat)}

// === accept: writes the coat behind the last one with a raw pointer
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let count = room.len();
    room.reserve(1);
    // SAFETY: there is room for one more, and the new length covers only written items
    unsafe {
        room.as_mut_ptr().add(count).write(coat);
        room.set_len(count + 1);
    }
    room
}

// === accept: moves the coats from the back, by recursion that halves the room
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    fn carry(mut from: Vec<String>, to: &mut Vec<String>) {
        if from.len() < 2 {
            to.extend(from.pop());
            return;
        }
        let back = from.split_off(from.len() / 2);
        carry(from, to);
        carry(back, to);
    }
    let mut new_room = Vec::new();
    carry(room, &mut new_room);
    carry(vec![coat], &mut new_room);
    new_room
}

// === reject: goes on with the old variable after the room has moved
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = room;
    new_room.push(coat);
    room
}

// === reject: hangs the coat in a clone of the room
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = room.clone();
    new_room.push(coat);
    new_room
}

// === reject: clone_from copies the coat into a new text
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(String::new());
    room.last_mut().unwrap().clone_from(&coat);
    room
}

// === reject: hangs the coat before the last one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let end = room.len().saturating_sub(1);
    room.insert(end, coat);
    room
}

// === reject: does not take an empty coat
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if !coat.is_empty() {
        room.push(coat);
    }
    room
}

// === reject: throws out the empty coats that hang there already
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.retain(|old| !old.is_empty());
    room.push(coat);
    room
}

// === reject: the room is full at 100 coats (again)
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    const HOOKS: usize = 100;
    if room.len() < HOOKS {
        room.push(coat);
    }
    room
}

// === reject: carries the coats over with a u8 counter
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let count = room.len() as u8;
    let mut new_room = Vec::new();
    for i in 0..count {
        new_room.push(std::mem::take(&mut room[i as usize]));
    }
    new_room.push(coat);
    new_room
}

// === reject: carries over at most 20 of the old coats
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = Vec::new();
    for (_, old) in (0..20).zip(room) {
        new_room.push(old);
    }
    new_room.push(coat);
    new_room
}

// === reject: only the last coat is still the original, the rest came through a slice
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut new_room = Vec::new();
    new_room.extend_from_slice(&room);
    new_room.push(coat);
    new_room
}

// === reject: clones the coats only when the list has no free place left
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if room.len() == room.capacity() {
        let mut bigger = Vec::with_capacity(room.len() * 2 + 1);
        for old in &room {
            bigger.push(old.clone());
        }
        room = bigger;
    }
    room.push(coat);
    room
}

// === reject: a copy only if the coat has more than 50 bytes
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    if coat.len() > 50 {
        room.push(coat[..].to_string());
    } else {
        room.push(coat);
    }
    room
}

// === reject: copies the text of an equal coat instead of hanging up the new one
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    let twin = room.iter().find(|old| **old == coat).cloned();
    room.push(twin.unwrap_or(coat));
    room
}

// === reject: the first coat in the room is replaced by a copy
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    if room.len() > 1 {
        let first = format!("{}", room[0]);
        room[0] = first;
    }
    room
}

// === reject: hangs the coat up twice
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat.clone());
    room.push(coat);
    room
}

// === reject: cuts the coat off at the first line break
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    if let Some(end) = coat.find('\n') {
        coat.truncate(end);
    }
    room.push(coat);
    room
}

// === reject: takes spaces off the end of the coat
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    while coat.ends_with(' ') {
        coat.pop();
    }
    room.push(coat);
    room
}

// === reject: writes the coat in small letters
pub fn hand_in(mut room: Vec<String>, mut coat: String) -> Vec<String> {
    coat.make_ascii_lowercase();
    room.push(coat);
    room
}

// === reject: one coat in the middle of a larger room is replaced by a copy
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let middle = room.len() / 2;
    let mut new_room = Vec::new();
    for (i, old) in room.into_iter().enumerate() {
        if i == middle && i > 1 {
            new_room.push(old.to_string());
        } else {
            new_room.push(old);
        }
    }
    new_room.push(coat);
    new_room
}
