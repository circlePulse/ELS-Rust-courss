mod track; // comes with the app, and can tell a coat from a copy of it
use cloakroom::hand_in;

fn room(coats: &[&str]) -> Vec<String> {
    coats.iter().map(|coat| coat.to_string()).collect()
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

#[test]
fn it_is_the_coat_itself_and_not_a_copy() {
    let mut roomy = String::with_capacity(500); // a text may have room to grow
    roomy.push_str("grey hat");
    for coat in [String::from("grey hat"), roomy] {
        let given = track::follow(&coat);
        let after = hand_in(room(&["grey hat", "red scarf"]), coat);
        assert!(after.last().is_some_and(|last| given.is(last)), "The last coat in the room is not the very one that was handed in. Move that coat to the end of the room, and do not copy it.");
    }
}

#[test]
fn the_other_coats_are_still_the_same_ones() {
    let before = room(&["black coat", "red scarf", "black coat"]);
    let given = [track::follow(&before[0]), track::follow(&before[1]), track::follow(&before[2])];
    let after = hand_in(before, String::from("black coat"));
    assert!(after.len() == 4 && given.iter().zip(&after).all(|(given, coat)| given.is(coat)), "The coats that were already in the room are not the same ones in the same places any more. Leave them where they are, and do not copy them.");
}
