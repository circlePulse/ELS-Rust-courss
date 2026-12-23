use exercise::{is_leap_year, shipping};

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
