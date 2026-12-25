use exercise::{Position, Route, is_round_trip, way_back};

fn route(name: &str, start: (i32, i32), end: (i32, i32)) -> Route {
    Route { name: name.to_string(), start: Position { x: start.0, y: start.1 }, end: Position { x: end.0, y: end.1 } }
}

#[test]
fn position_can_be_printed_and_compared() {
    let a = Position { x: 3, y: -5 };
    // derive prints the fields in the order of the definition, and any order is fine
    let text = format!("{a:?}");
    assert!(text == "Position { x: 3, y: -5 }" || text == "Position { y: -5, x: 3 }", "A position printed with {{:?}} is {text}. It should show x and y.");
    assert!(a == Position { x: 3, y: -5 }, "Two positions with the same x and y should be equal.");
    assert!(a != Position { x: 3, y: 5 }, "Positions with a different y should not be equal.");
    assert!(a != Position { x: -3, y: -5 }, "Positions with a different x should not be equal.");
    assert!(a != Position { x: -5, y: 3 }, "x and y are not interchangeable.");
}

#[test]
fn position_is_copied() {
    fn copied<T: Copy>(value: T) -> (T, T) {
        (value, value)
    }
    let a = Position { x: 3, y: 5 };
    let (b, c) = copied(a);
    assert_eq!((b.x, b.y, c.x, c.y, a.x, a.y), (3, 5, 3, 5, 3, 5), "two copies of a position, and the position itself");
}

#[test]
fn route_can_be_printed_compared_and_cloned() {
    let a = route("Ferry", (3, 5), (7, 1));
    let text = format!("{a:?}");
    for field in [String::from("name: \"Ferry\""), format!("start: {:?}", a.start), format!("end: {:?}", a.end)] {
        assert!(text.starts_with("Route {") && text.contains(&field), "A route printed with {{:?}} is {text}. It should show {field}.");
    }
    let b = a.clone();
    assert!(a == b, "A clone of a route should be equal to the route.");
    assert!(a != route("Bus", (3, 5), (7, 1)), "Routes with different names should not be equal.");
    assert!(a != route("Ferry", (3, 5), (7, 2)), "Routes with a different end should not be equal.");
    assert!(a != route("Ferry", (3, 4), (7, 1)), "Routes with a different start should not be equal.");
}

#[test]
fn way_back_swaps_start_and_end() {
    let there = route("Ferry", (3, 5), (7, 1));
    let back: Route = way_back(&there);
    assert_eq!(back, route("Ferry", (7, 1), (3, 5)), "way_back of a route from (3, 5) to (7, 1)");
    assert_eq!(there, route("Ferry", (3, 5), (7, 1)), "the original route after way_back");
}

#[test]
fn way_back_keeps_the_name() {
    for name in ["", " ", "Round the island", "Zoë", "two\nlines", "{name}", "C:\\new", "a\0b"] {
        assert_eq!(way_back(&route(name, (0, 0), (1, 2))).name, name, "the name after way_back");
    }
}

#[test]
fn way_back_twice_is_the_same_route() {
    for (a, b) in [((0, 0), (0, 0)), ((1, 2), (3, 4)), ((-1000, 1000), (1000, -1000)), ((5, 5), (5, 6))] {
        let there = route("Ferry", a, b);
        assert_eq!(way_back(&there), route("Ferry", b, a), "way_back of a route from {a:?} to {b:?}");
        assert_eq!(way_back(&way_back(&there)), there, "way_back twice, from {a:?} to {b:?}");
    }
}

#[test]
fn is_round_trip_compares_start_and_end() {
    for (a, b, same) in [
        ((3, 5), (3, 5), true), ((3, 5), (7, 1), false), ((3, 5), (3, 6), false), ((3, 5), (4, 5), false), ((3, 5), (5, 3), false),
        ((0, 0), (0, 0), true), ((-3, 5), (3, 5), false), ((3, 5), (3, -5), false), ((-1000, 1000), (-1000, 1000), true), ((0, 4), (1, 3), false), ((2, 6), (3, 4), false),
    ] {
        assert_eq!(is_round_trip(&route("Ferry", a, b)), same, "is_round_trip for a route from {a:?} to {b:?}");
    }
}
