use exercise::{is_leap_year, larger, shipping};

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
fn shipping_has_a_fixed_price_up_to_10_kilos() {
    assert_eq!(shipping(1), 5, "shipping(1)");
    assert_eq!(shipping(2), 5, "shipping(2)");
    assert_eq!(shipping(3), 9, "shipping(3)");
    assert_eq!(shipping(10), 9, "shipping(10)");
}

#[test]
fn shipping_adds_1_for_every_kilo_above_10() {
    assert_eq!(shipping(11), 10, "shipping(11)");
    assert_eq!(shipping(14), 13, "shipping(14)");
    assert_eq!(shipping(1000), 999, "shipping(1000)");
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
    assert_eq!(is_leap_year(1900), false, "is_leap_year(1900)");
    assert_eq!(is_leap_year(2100), false, "is_leap_year(2100)");
    assert_eq!(is_leap_year(2000), true, "is_leap_year(2000)");
    assert_eq!(is_leap_year(2400), true, "is_leap_year(2400)");
}
