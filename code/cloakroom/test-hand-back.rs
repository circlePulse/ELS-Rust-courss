mod track; // comes with the app, and can tell a coat from a copy of it
use cloakroom::hand_back;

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

fn check(coats: usize, number: usize) {
    let (room, coat) = hand_back(numbered(coats), number);
    assert_eq!(coat, format!("coat {number}"), "the coat from hand_back(coat 0 to coat {}, {number})", coats - 1);
    assert_eq!(room.len(), coats - 1, "the number of coats left after hand_back(coat 0 to coat {}, {number})", coats - 1);
    for place in 0..coats - 1 {
        let expected = if place < number { place } else { place + 1 };
        assert_eq!(room[place], format!("coat {expected}"), "the coat now at number {place} after hand_back(coat 0 to coat {}, {number})", coats - 1);
    }
}

#[test]
fn works_for_every_number_in_a_small_room() {
    for coats in 1..=6 {
        for number in 0..coats {
            check(coats, number);
        }
    }
}

#[test]
fn works_for_every_number_in_a_larger_room() {
    for number in 0..20 {
        check(20, number);
    }
}

#[test]
fn works_for_a_huge_room() {
    for number in [0, 1, 50, 99, 100, 126, 127, 128, 129, 254, 255, 256, 257, 298, 299] {
        check(300, number);
    }
}

#[test]
fn works_for_short_and_long_texts() {
    for length in [1, 2, 10, 20, 21, 30, 50, 60, 61, 100, 101, 127, 128, 255, 256, 257, 1000] {
        let text = long_text(length);
        let (room, coat) = hand_back(vec![text.clone(), text.clone()], 1);
        assert_eq!((room, coat), (vec![text.clone()], text), "hand_back(two coats of {length} letters, 1)");
    }
}

#[test]
fn every_room_stands_alone() {
    for _ in 0..10 {
        for number in 0..3 {
            check(3, number);
        }
    }
}

// all coats look the same here, so only following the coat can tell which one came back
fn check_coat(coats: usize, number: usize, text: &str) {
    let mut before = vec![String::from(text); coats];
    before[number].reserve(500); // a text may have room to grow
    let given = track::follow(&before[number]);
    assert!(given.is(&hand_back(before, number).1), "This is not the very coat that hung at number {number} of {coats}. Take that coat out of the room, and do not copy it.");
}

#[test]
fn it_is_the_coat_itself_and_not_a_copy() {
    for (coats, number) in [(1, 0), (2, 0), (2, 1), (3, 0), (3, 1), (3, 2), (12, 0), (12, 3), (12, 4), (12, 5), (12, 11), (40, 20), (40, 39)] {
        check_coat(coats, number, "grey hat");
    }
    for (coats, number) in [(1, 0), (3, 1), (12, 11)] {
        check_coat(coats, number, &long_text(60));
        check_coat(coats, number, &long_text(1000));
    }
}

#[test]
fn the_other_coats_are_still_the_same_ones() {
    for (coats, number, room_to_grow) in [(4, 1, 0), (4, 1, 1000), (12, 0, 0), (12, 11, 0), (30, 0, 0), (30, 4, 1000), (30, 15, 0), (30, 29, 0)] {
        let mut before = vec![String::from("black coat"); coats];
        before.reserve(room_to_grow); // a list may have room to grow
        before[coats / 2] = long_text(1000);
        let mut given: Vec<_> = before.iter().map(|coat| track::follow(coat)).collect();
        given.remove(number);
        let (after, _coat) = hand_back(before, number);
        assert!(after.len() == coats - 1 && given.iter().zip(&after).all(|(given, coat)| given.is(coat)), "The coats left in the room are not the same ones in the same order any more. Take one coat out, and leave the others as they are. This was number {number} of {coats}.");
    }
}
