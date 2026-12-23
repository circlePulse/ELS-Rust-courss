use exercise::{is_leap_year, larger, largest, shipping};

#[test]
fn larger_finds_the_larger_number() {
    assert_eq!(larger(4, 9), 9, "larger(4, 9)");
    assert_eq!(larger(9, 4), 9, "larger(9, 4)");
    assert_eq!(larger(-7, -2), -2, "larger(-7, -2)");
    assert_eq!(larger(0, -5), 0, "larger(0, -5)");
}

#[test]
fn larger_works_for_equal_numbers() {
    assert_eq!(larger(6, 6), 6, "larger(6, 6)");
}

#[test]
fn larger_works_for_every_i32() {
    // i32::MAX is the largest number that fits into an i32, and i32::MIN the smallest
    assert_eq!(larger(i32::MAX, i32::MIN), i32::MAX, "larger(i32::MAX, i32::MIN)");
    assert_eq!(larger(i32::MIN, i32::MAX), i32::MAX, "larger(i32::MIN, i32::MAX)");
    assert_eq!(larger(2_000_000_001, 2_000_000_000), 2_000_000_001, "larger(2_000_000_001, 2_000_000_000)");
}

#[test]
fn shipping_has_a_fixed_price_up_to_10_kilos() {
    assert_eq!(shipping(1), 5, "shipping(1)");
    assert_eq!(shipping(2), 5, "shipping(2)");
    for weight in 3..=10 {
        assert_eq!(shipping(weight), 9, "shipping({weight})");
    }
}

#[test]
fn shipping_adds_1_for_every_kilo_above_10() {
    assert_eq!(shipping(11), 10, "shipping(11)");
    assert_eq!(shipping(14), 13, "shipping(14)");
    assert_eq!(shipping(1000), 999, "shipping(1000)");
    for weight in 11..=1000 {
        let more = shipping(weight) - shipping(weight - 1);
        assert_eq!(more, 1, "how much more shipping({weight}) is than shipping({weight} - 1)");
    }
}

#[test]
fn leap_years_are_divisible_by_4() {
    assert_eq!(is_leap_year(2024), true, "is_leap_year(2024)");
    assert_eq!(is_leap_year(2026), false, "is_leap_year(2026)");
    assert_eq!(is_leap_year(2027), false, "is_leap_year(2027)");
    assert_eq!(is_leap_year(4), true, "is_leap_year(4)");
}

#[test]
fn whole_centuries_are_an_exception() {
    for year in [100, 200, 500, 1000, 1500, 1700, 1800, 1900, 2100, 2500, 9900] {
        assert_eq!(is_leap_year(year), false, "is_leap_year({year})");
    }
    for year in [400, 800, 1200, 1600, 2000, 2400, 4000, 9600] {
        assert_eq!(is_leap_year(year), true, "is_leap_year({year})");
    }
}

#[test]
fn no_leap_year_is_missing() {
    let mut count = 0;
    for year in 1..=9999 {
        if is_leap_year(year) {
            count += 1;
        }
    }
    assert_eq!(count, 2424, "how many years from 1 to 9999 are leap years");
}

#[test]
fn largest_finds_the_largest_of_three() {
    assert_eq!(largest(4, 7, 9), 9, "largest(4, 7, 9)");
    assert_eq!(largest(4, 9, 7), 9, "largest(4, 9, 7)");
    assert_eq!(largest(9, 4, 7), 9, "largest(9, 4, 7)");
    assert_eq!(largest(9, 7, 4), 9, "largest(9, 7, 4)");
    assert_eq!(largest(-7, -2, -5), -2, "largest(-7, -2, -5)");
}

#[test]
fn largest_works_for_equal_numbers() {
    assert_eq!(largest(9, 9, 4), 9, "largest(9, 9, 4)");
    assert_eq!(largest(9, 4, 9), 9, "largest(9, 4, 9)");
    assert_eq!(largest(4, 9, 9), 9, "largest(4, 9, 9)");
    assert_eq!(largest(6, 6, 6), 6, "largest(6, 6, 6)");
}

#[test]
fn largest_works_for_every_i32() {
    // each group is sorted, so the last number is the largest
    for [low, middle, high] in [[-3, 0, 3], [-3, -2, -1], [0, 0, 1], [0, 1, 1], [-1_000_000, 5, 1_000_000], [i32::MIN, 0, i32::MAX], [i32::MIN, i32::MIN, i32::MIN + 1], [i32::MAX - 1, i32::MAX, i32::MAX], [1_999_999_999, 2_000_000_000, 2_000_000_001]] {
        for (a, b, c) in [(low, middle, high), (low, high, middle), (middle, low, high), (middle, high, low), (high, low, middle), (high, middle, low)] {
            assert_eq!(largest(a, b, c), high, "largest({a}, {b}, {c})");
        }
    }
}
