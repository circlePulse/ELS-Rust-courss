mod track; // comes with the app, and can tell a coat from a copy of it
use cloakroom::inventory;

fn room(coats: &[&str]) -> Vec<String> {
    coats.iter().map(|coat| coat.to_string()).collect()
}
// a room with "coat 0", "coat 1" and so on
fn numbered(coats: usize) -> Vec<String> {
    (0..coats).map(|n| format!("coat {n}")).collect()
}
fn long_text(length: usize) -> String {
    "Zoë's  coat ".chars().cycle().take(length).collect()
}
const FULL: [&str; 12] = ["red scarf", "black coat", "black coat", "", "grey hat", "Zoë's gloves", "  wide cape  ", "red scarf", "cape, wet\nhang it apart", "a very long coat with golden buttons, two belts and a hood", "10", "2"];

#[test]
fn both_lists_name_every_coat() {
    let (room, list): (Vec<String>, Vec<String>) = inventory(room(&["red scarf", "black coat"]));
    assert_eq!(room, ["red scarf", "black coat"], "the room after inventory([\"red scarf\", \"black coat\"])");
    assert_eq!(list, ["red scarf", "black coat"], "the list from inventory([\"red scarf\", \"black coat\"])");
}

#[test]
fn works_for_a_full_room_with_equal_coats() {
    let (room, list) = inventory(room(&FULL));
    assert_eq!(room, FULL, "the room after inventory(a room with {} coats)", FULL.len());
    assert_eq!(list, FULL, "the list from inventory(a room with {} coats)", FULL.len());
}

#[test]
fn an_empty_room_gives_an_empty_list() {
    let (room, list) = inventory(vec![]);
    assert_eq!((room.len(), list.len()), (0, 0), "the lengths after inventory([])");
}

fn check_room(coats: usize) {
    let (room, list) = inventory(numbered(coats));
    assert_eq!((room.len(), list.len()), (coats, coats), "the lengths after inventory(a room with {coats} coats)");
    for number in 0..coats {
        let coat = format!("coat {number}");
        assert_eq!(room[number], coat, "number {number} in the room after inventory(a room with {coats} coats)");
        assert_eq!(list[number], coat, "number {number} in the list from inventory(a room with {coats} coats)");
    }
}

#[test]
fn works_for_small_rooms() {
    for coats in 0..=20 {
        check_room(coats);
    }
}

#[test]
fn works_for_huge_rooms() {
    for coats in [30, 60, 99, 100, 101, 127, 128, 129, 200, 254, 255, 256, 257, 1000] {
        check_room(coats);
    }
}

#[test]
fn works_for_short_and_long_texts() {
    for length in [1, 2, 10, 20, 21, 30, 50, 60, 61, 100, 101, 127, 128, 255, 256, 257, 1000] {
        let coat = long_text(length);
        let (room, list) = inventory(vec![coat.clone()]);
        assert_eq!(room, [coat.clone()], "the room after inventory(a room with a coat of {length} letters)");
        assert_eq!(list, [coat], "the list from inventory(a room with a coat of {length} letters)");
    }
}

#[test]
fn every_list_stands_alone() {
    for _ in 0..5 {
        for coats in [&["red scarf", "black coat"][..], &["grey hat"], &["blue cap"], &[]] {
            let (room, list) = inventory(room(coats));
            assert_eq!(room, coats, "the room after inventory({coats:?}), after other rooms");
            assert_eq!(list, coats, "the list from inventory({coats:?}), after other rooms");
        }
    }
}

fn check_originals(before: Vec<String>) {
    let coats = before.len();
    let given: Vec<_> = before.iter().map(|coat| track::follow(coat)).collect();
    let (room, _list) = inventory(before);
    assert!(room.len() == coats && given.iter().zip(&room).all(|(given, coat)| given.is(coat)), "The first list does not hold the original coats in their places. Return the originals first and the copies second. The room had {coats} coats.");
}

#[test]
fn the_room_keeps_the_original_coats() {
    let mut roomy = String::with_capacity(500); // a text may have room to grow
    roomy.push_str("black coat");
    check_originals(vec![String::from("black coat"), String::from("red scarf"), roomy]);
    for coats in [1, 4, 5, 13, 40] {
        check_originals(numbered(coats));
        let mut roomy = Vec::with_capacity(1000); // a list may have room to grow
        roomy.extend(numbered(coats));
        check_originals(roomy);
    }
    check_originals(vec![long_text(60), long_text(1000), long_text(1000)]);
}
