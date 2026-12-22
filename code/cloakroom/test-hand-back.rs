mod track; // comes with the app, and can tell a coat from a copy of it
use cloakroom::hand_back;

fn room(coats: &[&str]) -> Vec<String> {
    coats.iter().map(|coat| coat.to_string()).collect()
}
const SMALL: [&str; 4] = ["red scarf", "black coat", "grey hat", "blue gloves"];
const FULL: [&str; 12] = ["red scarf", "black coat", "black coat", "", "grey hat", "Zoë's gloves", "  wide cape  ", "red scarf", "cape, wet\nhang it apart", "a very long coat with golden buttons, two belts and a hood", "10", "2"];

#[test]
fn gives_back_the_right_coat() {
    for number in 0..4 {
        let (_room, coat): (Vec<String>, String) = hand_back(room(&SMALL), number);
        assert_eq!(coat, SMALL[number], "the coat from hand_back([red scarf, black coat, grey hat, blue gloves], {number})");
    }
}

#[test]
fn the_coat_is_no_longer_in_the_room() {
    assert_eq!(hand_back(room(&SMALL), 3).0, ["red scarf", "black coat", "grey hat"], "the room after hand_back([red scarf, black coat, grey hat, blue gloves], 3)");
}

#[test]
fn the_others_keep_their_order() {
    assert_eq!(hand_back(room(&SMALL), 0).0, ["black coat", "grey hat", "blue gloves"], "the room after hand_back([red scarf, black coat, grey hat, blue gloves], 0)");
}

#[test]
fn the_last_coat_leaves_an_empty_room() {
    let (room, coat) = hand_back(vec![String::from("grey hat")], 0);
    assert_eq!((room.len(), coat.as_str()), (0, "grey hat"), "coats left and the coat from hand_back([grey hat], 0)");
}

#[test]
fn works_for_a_full_room_with_equal_coats() {
    for number in 0..FULL.len() {
        let mut left = FULL.to_vec();
        let expected = left.remove(number);
        let (room, coat) = hand_back(room(&FULL), number);
        assert_eq!(coat, expected, "the coat from hand_back(a room with {} coats, {number})", FULL.len());
        assert_eq!(room, left, "the room after hand_back(a room with {} coats, {number})", FULL.len());
    }
}

#[test]
fn works_for_a_huge_room() {
    let coats: Vec<String> = (0..300).map(|n| format!("coat {n}")).collect();
    assert_eq!(hand_back(coats, 256).1, "coat 256", "the coat from hand_back(a room with coat 0 to coat 299, 256)");
}

#[test]
fn it_is_the_coat_itself_and_not_a_copy() {
    for number in 0..3 {
        let mut roomy = String::with_capacity(500); // a text may have room to grow
        roomy.push_str("grey hat");
        let before = vec![String::from("grey hat"), String::from("grey hat"), roomy];
        let given = track::follow(&before[number]);
        assert!(given.is(&hand_back(before, number).1), "This is not the very coat that hung at number {number}. Take that coat out of the room, and do not copy it.");
    }
}

#[test]
fn the_other_coats_are_still_the_same_ones() {
    let before = room(&["black coat", "red scarf", "black coat", "black coat"]);
    let given = [track::follow(&before[0]), track::follow(&before[2]), track::follow(&before[3])];
    let (after, _coat) = hand_back(before, 1);
    assert!(after.len() == 3 && given.iter().zip(&after).all(|(given, coat)| given.is(coat)), "The coats left in the room are not the same ones in the same order any more. Take one coat out, and leave the others as they are.");
}
