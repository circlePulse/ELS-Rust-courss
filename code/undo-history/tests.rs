#![allow(unused_mut)]
use exercise::History;

// A type without any traits: it can't be compared, cloned or printed.
struct Drawing {
    lines: u32,
}

// Another one, which can only be compared.
#[derive(PartialEq)]
struct Colour {
    red: u8,
}

#[test]
fn push_and_latest() {
    let mut history = History::new(3);
    assert!(history.latest().is_none(), "latest() of a new history should be None");
    for value in [4, 9, 4, 7, 7, 1] {
        history.push(value);
        assert_eq!(history.latest(), Some(&value), "latest() right after push({value})");
        assert_eq!(history.latest(), Some(&value), "latest() a second time after push({value})");
    }
}

#[test]
fn undo_returns_the_values_from_the_newest_to_the_oldest() {
    let mut history = History::new(5);
    for value in [1, 2, 3] {
        history.push(value);
    }
    assert_eq!(history.undo(), Some(3), "the first undo() after 1, 2 and 3");
    assert_eq!(history.latest(), Some(&2), "latest() after the first undo()");
    history.push(8);
    for expected in [Some(8), Some(2), Some(1), None, None] {
        assert_eq!(history.undo(), expected, "undo() after 1, 2, 3, undo and 8, one after the other");
    }
    history.push(6);
    assert_eq!(history.latest(), Some(&6), "latest() after a push into a history that is empty again");
}

#[test]
fn push_removes_the_oldest_value_if_the_history_is_full() {
    for limit in [1, 2, 3, 4, 10, 100, 300] {
        for count in [1, 2, 3, 4, 5, 11, 250, 400] {
            let mut history = History::new(limit);
            for value in 1..=count {
                history.push(value);
            }
            let mut left = Vec::new();
            while let Some(value) = history.undo() {
                left.push(value);
                assert!(left.len() <= limit, "a history with room for {limit} gave back more than that after {count} values");
            }
            let mut expected = Vec::new();
            for value in (1..=count).rev() {
                if expected.len() < limit {
                    expected.push(value);
                }
            }
            assert_eq!(left, expected, "all undo() after the values 1 to {count}, with room for {limit}");
        }
    }
}

#[test]
fn push_after_undo_has_room_again() {
    let mut history = History::new(3);
    for value in [1, 2, 3, 4] {
        history.push(value);
    }
    history.undo();
    history.push(5);
    for expected in [Some(5), Some(3), Some(2), None] {
        assert_eq!(history.undo(), expected, "undo() after 1, 2, 3, 4, undo and 5, with room for 3");
    }
}

#[test]
fn contains_looks_at_the_values_that_are_left() {
    let mut history = History::new(3);
    assert!(!history.contains(&"a".to_string()), "a new history contains nothing");
    for value in ["a", "b", "c", "d"] {
        history.push(value.to_string());
    }
    for (value, expected) in [("a", false), ("b", true), ("c", true), ("d", true), ("D", false), ("", false)] {
        assert_eq!(history.contains(&value.to_string()), expected, "contains({value:?}) after a, b, c and d, with room for 3");
    }
    history.undo();
    assert!(!history.contains(&"d".to_string()), "contains(\"d\") after undo() removed it");
    assert!(history.contains(&"b".to_string()), "contains(\"b\") after undo() removed the d");
    let mut depths = History::new(2);
    depths.push(2.5);
    assert!(depths.contains(&2.5), "contains(2.5) in a History<f64>");
    let mut colours = History::new(2);
    colours.push(Colour { red: 9 });
    assert!(colours.contains(&Colour { red: 9 }), "contains() with a type that only has PartialEq, and a value that is there");
    assert!(!colours.contains(&Colour { red: 8 }), "contains() with a type that only has PartialEq, and a value that isn't there");
}

#[test]
fn default_has_room_for_10() {
    let mut history = History::default();
    assert!(history.latest().is_none(), "latest() of History::default() should be None");
    for value in 1..=12 {
        history.push(value);
    }
    let mut left = Vec::new();
    while let Some(value) = history.undo() {
        left.push(value);
        assert!(left.len() <= 12, "undo() never returns None");
    }
    assert_eq!(left, [12, 11, 10, 9, 8, 7, 6, 5, 4, 3], "all undo() of History::default() after the values 1 to 12");
}

#[test]
fn history_works_for_a_type_without_traits() {
    let mut history: History<Drawing> = Default::default();
    history.push(Drawing { lines: 3 });
    history.push(Drawing { lines: 8 });
    assert_eq!(history.latest().map(|drawing| drawing.lines), Some(8), "latest() in a History<Drawing>");
    assert_eq!(history.undo().map(|drawing| drawing.lines), Some(8), "undo() in a History<Drawing>");
    let mut other = History::new(1);
    other.push(Drawing { lines: 1 });
    other.push(Drawing { lines: 2 });
    assert_eq!(other.undo().map(|drawing| drawing.lines), Some(2), "undo() in a History<Drawing> with room for 1");
    assert!(other.undo().is_none(), "a second undo() in a History<Drawing> with room for 1");
}
