#![allow(unused_mut)]
use exercise::Harbour;

const NAMES: [&str; 9] = ["Alma", "Bo", "alma", "Alma ", "", " ", "Zoë", "名前", "{name}"];

#[test]
fn new_harbour_is_empty() {
    let mut harbour = Harbour::new();
    for name in NAMES {
        assert_eq!(harbour.berth_of(name), None, "berth_of {name:?} in a new harbour");
    }
}

#[test]
fn arrive_stores_the_berth() {
    let mut harbour = Harbour::new();
    for (i, name) in NAMES.into_iter().enumerate() {
        let old: Option<u32> = harbour.arrive(name, i as u32);
        assert_eq!(old, None, "arrive of {name:?}, which wasn't in the harbour yet");
    }
    for (i, name) in NAMES.into_iter().enumerate() {
        assert_eq!(harbour.berth_of(name), Some(i as u32), "berth_of {name:?}, which arrived at berth {i}");
        assert_eq!(harbour.berth_of(name), Some(i as u32), "berth_of {name:?}, asked a second time");
    }
    assert_eq!(harbour.berth_of("Cleo"), None, "berth_of \"Cleo\", which never arrived");
}

#[test]
fn arrive_again_moves_the_boat() {
    let mut harbour = Harbour::new();
    harbour.arrive("Alma", 4);
    harbour.arrive("Bo", 7);
    assert_eq!(harbour.arrive("Alma", 9), Some(4), "arrive of \"Alma\" at berth 9, when it was at berth 4");
    assert_eq!(harbour.berth_of("Alma"), Some(9), "berth_of \"Alma\" after it moved from berth 4 to 9");
    assert_eq!(harbour.arrive("Alma", 9), Some(9), "arrive of \"Alma\" at berth 9, when it was at berth 9 already");
    assert_eq!(harbour.arrive("Alma", 0), Some(9), "arrive of \"Alma\" at berth 0, when it was at berth 9");
    assert_eq!(harbour.arrive("Alma", 3), Some(0), "arrive of \"Alma\" at berth 3, when it was at berth 0");
    assert_eq!(harbour.berth_of("Bo"), Some(7), "berth_of \"Bo\", after only \"Alma\" moved");
}

#[test]
fn leave_after_the_boat_moved() {
    let mut harbour = Harbour::new();
    for berth in [4, 9, 9, 2] {
        harbour.arrive("Alma", berth);
    }
    assert!(harbour.leave("Alma"), "leave of \"Alma\" after it moved to other berths should return true");
    assert_eq!(harbour.berth_of("Alma"), None, "berth_of \"Alma\" after it moved to other berths and then left");
    assert!(!harbour.leave("Alma"), "leave of \"Alma\" a second time should return false");
    assert_eq!(harbour.arrive("Alma", 5), None, "arrive of \"Alma\" after it moved to other berths and then left");
}

#[test]
fn leave_keeps_the_others_at_the_same_berth() {
    let mut harbour = Harbour::new();
    for name in ["Alma", "Bo", "Cleo"] {
        harbour.arrive(name, 4);
    }
    assert!(harbour.leave("Bo"), "leave of \"Bo\", which shares berth 4 with two other boats, should return true");
    assert_eq!((harbour.berth_of("Alma"), harbour.berth_of("Bo"), harbour.berth_of("Cleo")), (Some(4), None, Some(4)), "berth_of \"Alma\", \"Bo\" and \"Cleo\", which shared berth 4, after only \"Bo\" left");
}

#[test]
fn arrive_lets_boats_share_a_berth() {
    let mut harbour = Harbour::new();
    assert_eq!(harbour.arrive("Alma", 4), None, "arrive of \"Alma\", which wasn't in the harbour yet");
    assert_eq!(harbour.arrive("Bo", 4), None, "arrive of \"Bo\" at the same berth as \"Alma\"");
    assert_eq!((harbour.berth_of("Alma"), harbour.berth_of("Bo")), (Some(4), Some(4)), "berth_of \"Alma\" and of \"Bo\", which share berth 4");
}

#[test]
fn leave_removes_only_this_boat() {
    let mut harbour = Harbour::new();
    for (i, name) in NAMES.into_iter().enumerate() {
        harbour.arrive(name, i as u32);
    }
    for i in 0..NAMES.len() {
        let was_there: bool = harbour.leave(NAMES[i]);
        assert!(was_there, "leave of {:?}, which is in the harbour, should return true", NAMES[i]);
        assert!(!harbour.leave(NAMES[i]), "leave of {:?}, which has already left, should return false", NAMES[i]);
        for k in 0..NAMES.len() {
            let expected = if k <= i { None } else { Some(k as u32) };
            assert_eq!(harbour.berth_of(NAMES[k]), expected, "berth_of {:?} after {:?} left", NAMES[k], NAMES[i]);
        }
    }
}

#[test]
fn leave_of_an_unknown_boat() {
    let mut harbour = Harbour::new();
    assert!(!harbour.leave("Alma"), "leave of \"Alma\" in an empty harbour should return false");
    harbour.arrive("Alma", 4);
    assert!(!harbour.leave("Bo"), "leave of \"Bo\", which never arrived, should return false");
    assert_eq!(harbour.berth_of("Alma"), Some(4), "berth_of \"Alma\" after leave of \"Bo\"");
}

#[test]
fn leave_and_come_back() {
    let mut harbour = Harbour::new();
    harbour.arrive("Alma", 4);
    harbour.leave("Alma");
    assert_eq!(harbour.arrive("Alma", 6), None, "arrive of \"Alma\" after it left");
    assert_eq!(harbour.berth_of("Alma"), Some(6), "berth_of \"Alma\" after it came back to berth 6");
}

#[test]
fn harbours_work_with_many_boats() {
    let (mut one, mut other) = (Harbour::new(), Harbour::new());
    for n in 0..500u32 {
        assert_eq!(one.arrive(&format!("Boat {n}"), n * 3), None, "arrive of boat number {n}");
    }
    for n in 0..500u32 {
        assert_eq!(one.berth_of(&format!("Boat {n}")), Some(n * 3), "berth_of boat number {n}, with 500 boats in the harbour");
    }
    assert_eq!(other.berth_of("Boat 1"), None, "berth_of \"Boat 1\" in another harbour, which is empty");
}
