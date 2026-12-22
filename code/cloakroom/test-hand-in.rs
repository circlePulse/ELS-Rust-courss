mod track; // comes with the app, and can tell a coat from a copy of it
use cloakroom::hand_in;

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
fn an_empty_room_gets_its_first_coat() {
    let after: Vec<String> = hand_in(vec![], String::from("red scarf"));
    assert_eq!(after, ["red scarf"], "hand_in([], \"red scarf\")");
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
fn works_for_a_full_room_and_any_coat() {
    for coat in FULL {
        let expected = [&FULL[..], &[coat]].concat();
        assert_eq!(hand_in(room(&FULL), String::from(coat)), expected, "hand_in(a room with {} coats, {coat:?})", FULL.len());
    }
}

fn check_room(coats: usize) {
    let after = hand_in(numbered(coats), format!("coat {coats}"));
    assert_eq!(after.len(), coats + 1, "the number of coats after hand_in(a room with {coats} coats, one more)");
    for number in 0..=coats {
        assert_eq!(after[number], format!("coat {number}"), "the coat at number {number} after hand_in(a room with {coats} coats, \"coat {coats}\")");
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
        assert_eq!(hand_in(vec![coat.clone()], coat.clone()), [coat.clone(), coat], "hand_in(a room with a coat of {length} letters, the same text again)");
    }
}

#[test]
fn every_room_stands_alone() {
    for _ in 0..5 {
        for coat in ["red scarf", "red scarf", "grey hat"] {
            assert_eq!(hand_in(vec![], String::from(coat)), [coat], "hand_in([], {coat:?}), after other rooms");
        }
    }
}

fn check_coat(coats: usize, coat: String) {
    let length = coat.chars().count();
    let given = track::follow(&coat);
    let after = hand_in(vec![String::from("grey hat"); coats], coat);
    assert!(after.last().is_some_and(|last| given.is(last)), "The last coat in the room is not the very one that was handed in. Move that coat to the end of the room, and do not copy it. The room had {coats} coats, and the text of the new one has {length} characters.");
}

#[test]
fn it_is_the_coat_itself_and_not_a_copy() {
    let mut roomy = String::with_capacity(500); // a text may have room to grow
    roomy.push_str("grey hat");
    check_coat(2, roomy);
    for coats in [0, 1, 4, 30] {
        check_coat(coats, String::from("grey hat"));
        check_coat(coats, String::from("cape, wet\nhang it apart"));
        check_coat(coats, long_text(60));
        check_coat(coats, long_text(1000));
    }
}

fn check_others(before: Vec<String>) {
    let coats = before.len();
    let given: Vec<_> = before.iter().map(|coat| track::follow(coat)).collect();
    let after = hand_in(before, String::from("black coat"));
    assert!(after.len() == coats + 1 && given.iter().zip(&after).all(|(given, coat)| given.is(coat)), "The coats that were already in the room are not the same ones in the same places any more. Leave them where they are, and do not copy them. The room had {coats} coats.");
}

#[test]
fn the_other_coats_are_still_the_same_ones() {
    check_others(room(&["black coat", "red scarf", "black coat"]));
    for coats in [1, 4, 5, 12, 40] {
        check_others(numbered(coats));
        let mut roomy = Vec::with_capacity(1000); // a list may have room to grow
        roomy.extend(numbered(coats));
        check_others(roomy);
    }
    check_others(vec![long_text(60), long_text(1000), long_text(1000)]);
}
