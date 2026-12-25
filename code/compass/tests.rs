use exercise::Direction;

const ALL: [Direction; 4] = [Direction::North, Direction::East, Direction::South, Direction::West];

#[test]
fn direction_can_be_printed_and_compared() {
    let names = ["North", "East", "South", "West"];
    for i in 0..4 {
        assert_eq!(format!("{:?}", ALL[i]), names[i], "Direction::{} printed with {{:?}}", names[i]);
        for k in 0..4 {
            assert_eq!(ALL[i] == ALL[k], i == k, "Direction::{} == Direction::{}", names[i], names[k]);
        }
    }
}

#[test]
fn direction_is_copied() {
    fn copied<T: Copy>(value: T) -> (T, T) {
        (value, value)
    }
    assert_eq!(copied(Direction::East), (Direction::East, Direction::East), "two copies of Direction::East");
}

#[test]
fn turn_right_goes_round_the_compass() {
    for i in 0..4 {
        let turned: Direction = ALL[i].turn_right();
        assert_eq!(turned, ALL[(i + 1) % 4], "turn_right of {:?}", ALL[i]);
    }
}

#[test]
fn turn_right_four_times_is_the_same_direction() {
    for start in ALL {
        assert_eq!(start.turn_right().turn_right().turn_right().turn_right(), start, "turn_right four times, starting with {start:?}");
    }
}

#[test]
fn opposite_is_on_the_other_side() {
    for i in 0..4 {
        let other: Direction = ALL[i].opposite();
        assert_eq!(other, ALL[(i + 2) % 4], "opposite of {:?}", ALL[i]);
    }
}

#[test]
fn is_vertical_for_north_and_south_only() {
    for (direction, vertical) in ALL.into_iter().zip([true, false, true, false]) {
        let result: bool = direction.is_vertical();
        assert_eq!(result, vertical, "is_vertical of {direction:?}");
    }
}
