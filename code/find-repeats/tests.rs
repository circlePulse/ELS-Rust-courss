use exercise::{Position, first_repeat, visited};
use std::collections::HashSet;

#[test]
fn first_repeat_finds_the_first_repeat() {
    let cases: [(&[u32], u32); 11] = [
        (&[4, 7, 9, 7, 4], 7), (&[4, 7, 4, 7], 4), (&[4, 4], 4), (&[1, 2, 3, 1], 1), (&[1, 2, 3, 3, 2, 1], 3), (&[0, 5, 0], 0),
        (&[9, 1, 1, 9], 1), (&[7, 7, 7], 7), (&[5, 1, 2, 5, 1], 5), (&[1, 2, 3, 4, 2, 4, 3], 2), (&[u32::MAX, 0, u32::MAX], u32::MAX),
    ];
    for (numbers, expected) in cases {
        let result: Option<u32> = first_repeat(numbers);
        assert_eq!(result, Some(expected), "first_repeat of {numbers:?}");
    }
}

#[test]
fn first_repeat_without_a_repeat() {
    for numbers in [&[][..], &[4], &[4, 7, 9], &[0, 1, 2, 3], &[3, 2, 1]] {
        assert_eq!(first_repeat(numbers), None, "first_repeat of {numbers:?}");
    }
}

#[test]
fn first_repeat_works_for_long_lists() {
    let mut numbers: Vec<u32> = (0..1000).collect();
    assert_eq!(first_repeat(&numbers), None, "first_repeat of the numbers from 0 to 999");
    numbers.push(0);
    assert_eq!(first_repeat(&numbers), Some(0), "first_repeat of the numbers from 0 to 999 and then 0");
    numbers[1000] = 999;
    assert_eq!(first_repeat(&numbers), Some(999), "first_repeat of the numbers from 0 to 999 and then 999");
}

fn check(path: &str, expected: &[(i32, i32)]) {
    let positions: HashSet<Position> = visited(path);
    let shown = if path.len() > 20 { "a long path" } else { path };
    for (x, y) in expected {
        assert!(positions.contains(&Position { x: *x, y: *y }), "visited({shown:?}) should contain the position x: {x}, y: {y}");
    }
    assert_eq!(positions.len(), expected.len(), "the number of positions in visited({shown:?})");
}

#[test]
fn visited_contains_the_start() {
    check("", &[(0, 0)]);
}

#[test]
fn visited_goes_in_every_direction() {
    check("N", &[(0, 0), (0, 1)]);
    check("S", &[(0, 0), (0, -1)]);
    check("E", &[(0, 0), (1, 0)]);
    check("W", &[(0, 0), (-1, 0)]);
    check("NNE", &[(0, 0), (0, 1), (0, 2), (1, 2)]);
    check("SWW", &[(0, 0), (0, -1), (-1, -1), (-2, -1)]);
}

#[test]
fn visited_counts_each_position_once() {
    check("NS", &[(0, 0), (0, 1)]);
    check("NESW", &[(0, 0), (0, 1), (1, 1), (1, 0)]);
    check("EWEWEW", &[(0, 0), (1, 0)]);
    check("NSSN", &[(0, 0), (0, 1), (0, -1)]);
    check("EENWWS", &[(0, 0), (1, 0), (2, 0), (2, 1), (1, 1), (0, 1)]);
}

#[test]
fn visited_tells_x_from_y() {
    check("EEN", &[(0, 0), (1, 0), (2, 0), (2, 1)]);
    check("NNE", &[(0, 0), (0, 1), (0, 2), (1, 2)]);
}

#[test]
fn visited_works_for_long_paths() {
    for (step, dx, dy) in [("N", 0, 1), ("S", 0, -1), ("E", 1, 0), ("W", -1, 0)] {
        let expected: Vec<(i32, i32)> = (0..=1000).map(|n| (n * dx, n * dy)).collect();
        check(&step.repeat(1000), &expected);
    }
}
