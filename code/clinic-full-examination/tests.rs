use exercise::{arrive, call_next, door_sign, let_ahead};

fn texts(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

// any type that holds a text will do
fn text(given: impl ToString) -> String {
    given.to_string()
}

const ODD: [&str; 11] = ["", "Ada", " ", " edges ", "Ada", "two\nlines", "{name}", r"C:\new", "a\0b", "Zoë", "Bo, come in."];

#[test]
fn arrive_says_the_number() {
    assert_eq!(arrive(&mut texts(&["Ada", "Bo"]), String::from("Cy")), "Cy, you are number 3.", "the result of arrive for [\"Ada\", \"Bo\"] and \"Cy\"");
    assert_eq!(arrive(&mut vec![], String::from("Ada")), "Ada, you are number 1.", "the result of arrive for an empty room and \"Ada\"");
}

#[test]
fn arrive_puts_the_person_at_the_end() {
    let mut room = texts(&["Ada", "Bo"]);
    arrive(&mut room, String::from("Cy"));
    assert_eq!(room, ["Ada", "Bo", "Cy"], "[\"Ada\", \"Bo\"] after \"Cy\" has arrived");
}

#[test]
fn arrive_works_for_every_name() {
    let mut room = Vec::with_capacity(5);
    for (i, name) in ODD.iter().enumerate() {
        assert_eq!(arrive(&mut room, name.to_string()), format!("{name}, you are number {}.", i + 1), "the result of arrive for {name:?}, with {i} people in the room");
        assert_eq!(room, ODD[..=i], "the room after {name:?} has arrived");
    }
}

#[test]
fn arrive_works_until_the_room_is_full() {
    let mut room = vec![];
    for n in 1..=1000 {
        assert_eq!(arrive(&mut room, format!("Guest {n}")), format!("Guest {n}, you are number {n}."), "the result of arrive with {} people in the room", n - 1);
    }
    assert!((1..=1000).all(|n| room[n - 1] == format!("Guest {n}")) && room.len() == 1000, "After 1000 people have arrived one by one, the list is wrong. It has {} names.", room.len());
}

#[test]
fn call_next_calls_the_first_person() {
    assert_eq!(call_next(&mut texts(&["Ada", "Bo", "Cy"])), "Ada, come in. 2 waiting.", "the result of call_next for [\"Ada\", \"Bo\", \"Cy\"]");
    assert_eq!(call_next(&mut texts(&["Ada"])), "Ada, come in. 0 waiting.", "the result of call_next for [\"Ada\"]");
}

#[test]
fn call_next_takes_the_person_out() {
    let mut room = texts(&["Ada", "Bo", "Cy"]);
    call_next(&mut room);
    assert_eq!(room, ["Bo", "Cy"], "[\"Ada\", \"Bo\", \"Cy\"] after call_next");
}

#[test]
fn call_next_works_until_the_room_is_empty() {
    let mut room = texts(&ODD);
    for (i, name) in ODD.iter().enumerate() {
        assert_eq!(call_next(&mut room), format!("{name}, come in. {} waiting.", ODD.len() - 1 - i), "the result of call_next when {name:?} is first");
        assert_eq!(room, ODD[i + 1..], "the room after {name:?} was called");
    }
    let mut room: Vec<String> = (0..1000).map(|n| format!("Guest {n}")).collect();
    for n in 0..1000 {
        assert_eq!(call_next(&mut room), format!("Guest {n}, come in. {} waiting.", 999 - n), "the result of call_next with {} people in the room", 1000 - n);
    }
}

#[test]
fn door_sign_says_free_or_busy() {
    assert_eq!(text(door_sign("Dr. Wu", true)), "Dr. Wu is free", "door_sign(\"Dr. Wu\", true)");
    assert_eq!(text(door_sign("Dr. Wu", false)), "Dr. Wu is busy", "door_sign(\"Dr. Wu\", false)");
}

#[test]
fn door_sign_works_for_every_name() {
    for name in ODD {
        assert_eq!(text(door_sign(name, true)), format!("{name} is free"), "door_sign({name:?}, true)");
        assert_eq!(text(door_sign(name, false)), format!("{name} is busy"), "door_sign({name:?}, false)");
    }
    for length in [1, 10, 50, 100, 255, 256, 500, 1000] {
        let name = "Dr. Wu ".repeat(200)[..length].to_string();
        assert!(text(door_sign(&name, true)) == format!("{name} is free"), "door_sign is wrong for a name of {length} bytes and true.");
    }
}

#[test]
fn let_ahead_changes_places_with_the_one_in_front() {
    let mut room = texts(&["Ada", "Bo", "Cy"]);
    let () = let_ahead(&mut room, 2);
    assert_eq!(room, ["Ada", "Cy", "Bo"], "[\"Ada\", \"Bo\", \"Cy\"] after let_ahead with position 2");
    let_ahead(&mut room, 1);
    assert_eq!(room, ["Cy", "Ada", "Bo"], "[\"Ada\", \"Cy\", \"Bo\"] after let_ahead with position 1");
}

#[test]
fn let_ahead_changes_nothing_for_the_first() {
    let mut room = texts(&["Ada", "Bo", "Cy"]);
    let_ahead(&mut room, 0);
    assert_eq!(room, ["Ada", "Bo", "Cy"], "[\"Ada\", \"Bo\", \"Cy\"] after let_ahead with position 0");
    let mut room = texts(&["Ada"]);
    let_ahead(&mut room, 0);
    assert_eq!(room, ["Ada"], "[\"Ada\"] after let_ahead with position 0");
}

#[test]
fn let_ahead_works_at_every_position() {
    for size in [1, 2, 3, 4, 7, 11, 100, 255, 256, 257, 500, 1000] {
        for place in (0..size).filter(|p| size <= 11 || [0, 1, 2, 99, 128, 254, 255, 256, size / 2, size - 2, size - 1].contains(p)) {
            let mut room: Vec<String> = (0..size).map(|n| format!("Guest {n}")).collect();
            let mut expected = room.clone();
            if place > 0 {
                expected.swap(place, place - 1);
            }
            let_ahead(&mut room, place);
            assert!(room == expected, "A room with {size} people is wrong after let_ahead with position {place}. Only two people who stand next to each other may change places.");
        }
    }
    let again = ["Ada", "Bo", "Bo", "", "", "Cy", "", "Bo"]; // the same name side by side, and empty ones
    for place in 1..again.len() {
        let mut room = texts(&again);
        let mut expected = room.clone();
        expected.swap(place, place - 1);
        let_ahead(&mut room, place);
        assert_eq!(room, expected, "{again:?} after let_ahead with position {place}");
    }
    for place in 1..ODD.len() {
        let mut room = texts(&ODD);
        let mut expected = room.clone();
        expected.swap(place, place - 1);
        let_ahead(&mut room, place);
        assert_eq!(room, expected, "{ODD:?} after let_ahead with position {place}");
    }
}

#[test]
fn a_whole_morning() {
    for _ in 0..3 {
        let mut room = vec![];
        arrive(&mut room, String::from("Ada"));
        arrive(&mut room, String::from("Bo"));
        assert_eq!(call_next(&mut room), "Ada, come in. 1 waiting.", "the result of call_next after Ada and Bo have arrived");
        assert_eq!(arrive(&mut room, String::from("Cy")), "Cy, you are number 2.", "the result when Cy arrives and Bo is waiting");
        let_ahead(&mut room, 1);
        assert_eq!(call_next(&mut room), "Cy, come in. 1 waiting.", "the result of call_next after Bo has let Cy go ahead");
        assert_eq!(room, ["Bo"], "the room at the end of the morning");
    }
}
