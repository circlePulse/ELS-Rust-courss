use cloakroom::hand_back;

fn room() -> Vec<String> {
    vec![String::from("red scarf"), String::from("black coat"), String::from("grey hat"), String::from("blue gloves")]
}

#[test]
fn gives_back_the_right_coat() {
    assert_eq!(hand_back(room(), 1).1, "black coat", "the coat from hand_back([red scarf, black coat, grey hat, blue gloves], 1)");
    assert_eq!(hand_back(room(), 0).1, "red scarf", "the coat from hand_back([red scarf, black coat, grey hat, blue gloves], 0)");
    assert_eq!(hand_back(room(), 3).1, "blue gloves", "the coat from hand_back([red scarf, black coat, grey hat, blue gloves], 3)");
}

#[test]
fn the_coat_is_no_longer_in_the_room() {
    assert_eq!(hand_back(room(), 3).0, ["red scarf", "black coat", "grey hat"], "the room after hand_back([red scarf, black coat, grey hat, blue gloves], 3)");
}

#[test]
fn the_others_keep_their_order() {
    assert_eq!(hand_back(room(), 0).0, ["black coat", "grey hat", "blue gloves"], "the room after hand_back([red scarf, black coat, grey hat, blue gloves], 0)");
}

#[test]
fn the_last_coat_leaves_an_empty_room() {
    let (room, coat) = hand_back(vec![String::from("grey hat")], 0);
    assert_eq!((room.len(), coat.as_str()), (0, "grey hat"), "coats left and the coat from hand_back([grey hat], 0)");
}

#[test]
fn it_is_the_coat_itself() {
    let room = room();
    let address = room[2].as_ptr();
    let (_room, coat) = hand_back(room, 2);
    assert!(coat.as_ptr() == address, "This is a copy of the coat. Take the coat itself out of the room.");
}

#[test]
fn the_other_coats_are_not_copied() {
    let before = room();
    let addresses = [before[0].as_ptr(), before[2].as_ptr(), before[3].as_ptr()];
    let (after, _coat) = hand_back(before, 1);
    assert!(after.iter().map(|c| c.as_ptr()).eq(addresses), "The coats left in the room are copies. Take one coat out of the room you were given, and return that room.");
}
