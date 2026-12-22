use exercise::stats;

fn check(numbers: [i32; 5], smallest: i32, largest: i32, average: f64) {
    let result = stats(numbers);
    assert_eq!(result.0, smallest, "the smallest of {numbers:?}");
    assert_eq!(result.1, largest, "the largest of {numbers:?}");
    // f64 can be off by a tiny amount, so anything this close counts as equal
    let close = (result.2 - average).abs() < 0.000000001;
    assert!(close, "the average of {numbers:?}\n  left: {}\n right: {average}", result.2);
}

#[test]
fn works_for_the_example() {
    check([4, 9, -2, 7, 4], -2, 9, 4.4);
}

#[test]
fn works_when_all_are_above_zero() {
    check([12, 15, 11, 19, 13], 11, 19, 14.0);
}

#[test]
fn works_when_all_are_below_zero() {
    check([-8, -3, -5, -20, -4], -20, -3, -8.0);
}

#[test]
fn looks_at_the_first_and_the_last_number() {
    check([30, 2, 3, 4, 1], 1, 30, 8.0);
    check([1, 4, 3, 2, 30], 1, 30, 8.0);
}

#[test]
fn does_not_round_the_average() {
    check([1, 0, 0, 0, 0], 0, 1, 0.2);
    check([-1, 0, 0, 0, 0], -1, 0, -0.2);
}

#[test]
fn works_when_all_are_equal() {
    check([6, 6, 6, 6, 6], 6, 6, 6.0);
}

#[test]
fn works_at_the_limits() {
    check([-1000, 1000, 1000, 1000, 1000], -1000, 1000, 600.0);
    check([1000, 1000, 1000, 1000, 1000], 1000, 1000, 1000.0);
    check([-1000, -1000, -1000, -1000, -1000], -1000, -1000, -1000.0);
}

#[test]
fn every_call_starts_afresh() {
    check([-1, 50, 3, 4, 5], -1, 50, 12.2);
    check([7, 8, 9, 10, 11], 7, 11, 9.0);
}
