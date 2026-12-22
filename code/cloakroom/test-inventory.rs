mod track; // comes with the app, and can tell a coat from a copy of it
use cloakroom::inventory;

fn room(coats: &[&str]) -> Vec<String> {
    coats.iter().map(|coat| coat.to_string()).collect()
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

#[test]
fn every_list_stands_alone() {
    inventory(room(&["red scarf"]));
    assert_eq!(inventory(room(&["grey hat"])).1, ["grey hat"], "the list from inventory([\"grey hat\"]), after another room");
}

#[test]
fn the_room_keeps_the_original_coats() {
    let mut roomy = String::with_capacity(500); // a text may have room to grow
    roomy.push_str("black coat");
    let before = vec![String::from("black coat"), String::from("red scarf"), roomy];
    let given = [track::follow(&before[0]), track::follow(&before[1]), track::follow(&before[2])];
    let (room, _list) = inventory(before);
    assert!(room.len() == 3 && given.iter().zip(&room).all(|(given, coat)| given.is(coat)), "The first list does not hold the original coats in their places. Return the originals first and the copies second.");
}
