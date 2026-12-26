use exercise::{cancel, reserve, SeatError};

fn seats(names: &[&str]) -> Vec<Option<String>> {
    names.iter().map(|name| if *name == "-" { None } else { Some(name.to_string()) }).collect()
}

#[test]
fn reserve_stores_the_name() {
    let mut row = seats(&["-", "Ada", "-"]);
    let result: Result<(), SeatError> = reserve(&mut row, 0, "Bo");
    assert_eq!(result, Ok(()), "reserve seat 0, which is free");
    assert_eq!(row, seats(&["Bo", "Ada", "-"]), "the seats after Bo reserved seat 0");
    assert_eq!(reserve(&mut row, 2, "Bo"), Ok(()), "reserve seat 2, which is free, for Bo again");
    assert_eq!(row, seats(&["Bo", "Ada", "Bo"]), "the seats after Bo reserved seat 2 too");
}

#[test]
fn reserve_refuses_a_seat_that_is_taken() {
    let mut row = seats(&["Cleo", "Ada", "-"]);
    for (seat, owner) in [(0, "Cleo"), (1, "Ada")] {
        for name in ["Bo", owner, ""] {
            assert_eq!(reserve(&mut row, seat, name), Err(SeatError::Taken(owner.to_string())), "reserve seat {seat}, which belongs to {owner}, for {name:?}");
            assert_eq!(row, seats(&["Cleo", "Ada", "-"]), "the seats after {name:?} tried to get seat {seat}");
        }
    }
}

#[test]
fn reserve_needs_a_seat_that_exists() {
    let mut row = seats(&["-", "Ada", "-"]);
    for seat in [3, 4, 100, 256, usize::MAX] {
        assert_eq!(reserve(&mut row, seat, "Bo"), Err(SeatError::NoSuchSeat), "reserve seat {seat} of 3");
        assert_eq!(row, seats(&["-", "Ada", "-"]), "the seats after Bo tried to get seat {seat}");
    }
    assert_eq!(reserve(&mut [], 0, "Bo"), Err(SeatError::NoSuchSeat), "reserve seat 0 without any seats");
}

#[test]
fn reserve_accepts_every_name() {
    for name in ["Zoë", "", "Ada, Bo", "None", "free"] {
        let mut row = seats(&["-"]);
        assert_eq!(reserve(&mut row, 0, name), Ok(()), "reserve for {name:?}");
        assert_eq!(row, [Some(name.to_string())], "the seats after {name:?} reserved the only one");
        assert_eq!(reserve(&mut row, 0, "Bo"), Err(SeatError::Taken(name.to_string())), "reserve the seat of {name:?} for Bo");
    }
}

#[test]
fn cancel_returns_the_name() {
    let mut row = seats(&["Cleo", "Ada", "-", ""]);
    let result: Result<String, SeatError> = cancel(&mut row, 1);
    assert_eq!(result, Ok("Ada".to_string()), "cancel seat 1, which belongs to Ada");
    assert_eq!(row, seats(&["Cleo", "-", "-", ""]), "the seats after Ada cancelled seat 1");
    assert_eq!(cancel(&mut row, 0), Ok("Cleo".to_string()), "cancel seat 0, which belongs to Cleo");
    assert_eq!(cancel(&mut row, 3), Ok(String::new()), "cancel seat 3, which belongs to a person with an empty name");
    assert_eq!(row, seats(&["-", "-", "-", "-"]), "the seats after everyone cancelled");
}

#[test]
fn cancel_frees_only_one_seat() {
    let mut row = seats(&["Ada", "Bo", "Ada", "Ada"]);
    assert_eq!(cancel(&mut row, 2), Ok("Ada".to_string()), "cancel seat 2, one of the three seats of Ada");
    assert_eq!(row, seats(&["Ada", "Bo", "-", "Ada"]), "the seats after Ada cancelled only seat 2");
    assert_eq!(cancel(&mut row, 3), Ok("Ada".to_string()), "cancel seat 3, another seat of Ada");
    assert_eq!(row, seats(&["Ada", "Bo", "-", "-"]), "the seats after Ada cancelled seat 3 too");
}

#[test]
fn cancel_needs_a_seat_that_is_taken() {
    let mut row = seats(&["-", "Ada"]);
    assert_eq!(cancel(&mut row, 0), Err(SeatError::NotTaken), "cancel seat 0, which is free");
    assert_eq!(cancel(&mut row, 1), Ok("Ada".to_string()), "cancel seat 1, which belongs to Ada");
    assert_eq!(cancel(&mut row, 1), Err(SeatError::NotTaken), "cancel seat 1 a second time");
    assert_eq!(row, seats(&["-", "-"]), "the seats at the end");
}

#[test]
fn cancel_needs_a_seat_that_exists() {
    let mut row = seats(&["-", "Ada"]);
    for seat in [2, 3, 100, 256, usize::MAX] {
        assert_eq!(cancel(&mut row, seat), Err(SeatError::NoSuchSeat), "cancel seat {seat} of 2");
    }
    assert_eq!(cancel(&mut [], 0), Err(SeatError::NoSuchSeat), "cancel seat 0 without any seats");
    assert_eq!(row, seats(&["-", "Ada"]), "the seats at the end");
}

#[test]
fn cancel_makes_the_seat_free_again() {
    let mut row = seats(&["Ada"]);
    assert_eq!(cancel(&mut row, 0), Ok("Ada".to_string()), "cancel the seat of Ada");
    assert_eq!(reserve(&mut row, 0, "Bo"), Ok(()), "reserve the same seat for Bo");
    assert_eq!(reserve(&mut row, 0, "Ada"), Err(SeatError::Taken("Bo".to_string())), "reserve it for Ada again");
}
