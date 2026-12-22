use cloakroom::hand_in;

fn room(coats: &[&str]) -> Vec<String> {
    coats.iter().map(|c| c.to_string()).collect()
}

#[test]
fn an_empty_room_gets_its_first_coat() {
    assert_eq!(hand_in(vec![], String::from("red scarf")), ["red scarf"], "hand_in([], \"red scarf\")");
}

#[test]
fn a_new_coat_goes_to_the_end() {
    assert_eq!(hand_in(room(&["red scarf", "black coat"]), String::from("grey hat")), ["red scarf", "black coat", "grey hat"], "hand_in([\"red scarf\", \"black coat\"], \"grey hat\")");
}

#[test]
fn two_equal_coats_are_both_kept() {
    assert_eq!(hand_in(room(&["black coat"]), String::from("black coat")), ["black coat", "black coat"], "hand_in([\"black coat\"], \"black coat\")");
}

#[test]
fn the_coat_itself_is_in_the_room() {
    let coat = String::from("grey hat");
    let address = coat.as_ptr();
    let after = hand_in(room(&["red scarf"]), coat);
    assert!(after.last().is_some_and(|c| c.as_ptr() == address), "The last coat in the room is not the one that was handed in. Move the coat into the room, do not copy it.");
}

#[test]
fn the_other_coats_are_not_copied() {
    let before = room(&["red scarf", "black coat"]);
    let addresses: Vec<_> = before.iter().map(|c| c.as_ptr()).collect();
    let after = hand_in(before, String::from("grey hat"));
    assert!(after.iter().take(2).map(|c| c.as_ptr()).eq(addresses), "The coats that were already in the room were replaced by copies. Add the new coat to the room you were given.");
}
