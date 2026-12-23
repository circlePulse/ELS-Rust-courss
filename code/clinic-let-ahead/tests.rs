use exercise::let_ahead;

fn texts(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

const ODD: [&str; 11] = ["", "Ada", " ", " edges ", "Ada", "two\nlines", "{name}", r"C:\new", "a\0b", "Zoë", "Bo, come in."];

#[test]
fn let_ahead_changes_places_with_the_one_in_front() {
    let mut room = texts(&["Ada", "Bo", "Cy"]);
    let () = let_ahead(&mut room, 2);
    assert_eq!(room, ["Ada", "Cy", "Bo"], "[\"Ada\", \"Bo\", \"Cy\"] after let_ahead with index 2");
    let_ahead(&mut room, 1);
    assert_eq!(room, ["Cy", "Ada", "Bo"], "[\"Ada\", \"Cy\", \"Bo\"] after let_ahead with index 1");
}

#[test]
fn let_ahead_changes_nothing_for_the_first() {
    let mut room = texts(&["Ada", "Bo", "Cy"]);
    let_ahead(&mut room, 0);
    assert_eq!(room, ["Ada", "Bo", "Cy"], "[\"Ada\", \"Bo\", \"Cy\"] after let_ahead with index 0");
    let mut room = texts(&["Ada"]);
    let_ahead(&mut room, 0);
    assert_eq!(room, ["Ada"], "[\"Ada\"] after let_ahead with index 0");
}

#[test]
fn let_ahead_works_at_every_index() {
    for size in [1, 2, 3, 4, 7, 11, 100, 255, 256, 257, 500, 1000] {
        for place in (0..size).filter(|p| size <= 11 || [0, 1, 2, 99, 128, 254, 255, 256, size / 2, size - 2, size - 1].contains(p)) {
            let mut room: Vec<String> = (0..size).map(|n| format!("Guest {n}")).collect();
            let mut expected = room.clone();
            if place > 0 {
                expected.swap(place, place - 1);
            }
            let_ahead(&mut room, place);
            assert!(room == expected, "A room with {size} people is wrong after let_ahead with index {place}. Only two people who stand next to each other should trade places.");
        }
    }
    let again = ["Ada", "Bo", "Bo", "", "", "Cy", "", "Bo"]; // the same name side by side, and empty ones
    for place in 1..again.len() {
        let mut room = texts(&again);
        let mut expected = room.clone();
        expected.swap(place, place - 1);
        let_ahead(&mut room, place);
        assert_eq!(room, expected, "{again:?} after let_ahead with index {place}");
    }
    for place in 1..ODD.len() {
        let mut room = texts(&ODD);
        let mut expected = room.clone();
        expected.swap(place, place - 1);
        let_ahead(&mut room, place);
        assert_eq!(room, expected, "{ODD:?} after let_ahead with index {place}");
    }
}
