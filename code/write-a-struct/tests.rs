use exercise::{Ferry, board, free_seats, new_ferry};

fn ferry(name: &str, seats: u32, passengers: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers }
}

#[test]
fn new_ferry_has_the_name_and_the_seats() {
    for name in ["Alma", "", " ", "Zoë 2", "two\nlines", "{name}", "Alma"] {
        for seats in [0, 1, 50, 255, 256, 1000] {
            let made: Ferry = new_ferry(name, seats);
            assert_eq!(made.name, name, "the name after new_ferry({name:?}, {seats})");
            assert_eq!(made.seats, seats, "the seats after new_ferry({name:?}, {seats})");
        }
    }
}

#[test]
fn new_ferry_is_empty() {
    for seats in [0, 1, 50, 1000] {
        assert_eq!(new_ferry("Alma", seats).passengers, 0, "the passengers after new_ferry(\"Alma\", {seats})");
    }
}

#[test]
fn free_seats_are_those_without_a_passenger() {
    assert_eq!(free_seats(&ferry("Alma", 10, 7)), 3, "free_seats with 10 seats and 7 passengers");
    for seats in [0u32, 1, 2, 10, 255, 256, 257, 1000] {
        for passengers in [0, 1, seats / 2, seats.saturating_sub(1), seats] {
            let passengers = passengers.min(seats);
            assert_eq!(free_seats(&ferry("Alma", seats, passengers)), seats - passengers, "free_seats with {seats} seats and {passengers} passengers");
        }
    }
}

fn check_board(seats: u32, passengers: u32, people: u32, after: u32, left: u32) {
    let mut alma = ferry("Alma", seats, passengers);
    let result: u32 = board(&mut alma, people);
    assert_eq!(result, left, "the result of board with {people} people, for {seats} seats and {passengers} passengers");
    assert_eq!(alma.passengers, after, "the passengers after board with {people} people, for {seats} seats and {passengers} passengers");
    assert_eq!((alma.name.as_str(), alma.seats), ("Alma", seats), "the name and the seats after board");
}

#[test]
fn board_with_room_for_all() {
    check_board(10, 7, 2, 9, 0);
    check_board(10, 7, 3, 10, 0);
    check_board(10, 0, 10, 10, 0);
    check_board(10, 7, 0, 7, 0);
}

#[test]
fn board_with_too_many_people() {
    check_board(10, 7, 5, 10, 2);
    check_board(10, 10, 4, 10, 4);
    check_board(0, 0, 3, 0, 3);
}

#[test]
fn board_works_for_every_size() {
    for seats in [0u32, 1, 2, 5, 100, 255, 256, 1000] {
        for passengers in [0, 1, seats / 2, seats] {
            let passengers = passengers.min(seats);
            for people in [0u32, 1, 2, 3, 99, 100, 255, 256, 500, 999, 1000] {
                let after = seats.min(passengers + people);
                check_board(seats, passengers, people, after, passengers + people - after);
            }
        }
    }
}

#[test]
fn board_several_times() {
    let mut alma = new_ferry("Alma", 10);
    let mut bo = new_ferry("Bo", 3);
    assert_eq!(board(&mut alma, 6), 0, "the first result of board, for 10 seats and 6 people");
    assert_eq!(board(&mut bo, 2), 0, "the result of board for another ferry, with 3 seats and 2 people");
    assert_eq!(board(&mut alma, 6), 2, "the second result of board, for 10 seats and another 6 people");
    assert_eq!(board(&mut alma, 1), 1, "the result of board when the ferry is already full");
    assert_eq!((alma.passengers, bo.passengers), (10, 2), "the passengers of the two ferries at the end");
}
