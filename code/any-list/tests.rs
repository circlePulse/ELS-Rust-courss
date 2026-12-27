use exercise::{joined, limit, without_repeats};
use std::cmp::Ordering;
use std::fmt;

// Each of these types has only the traits that one of the functions needs.
struct Depth(f64);

impl PartialEq for Depth {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl PartialOrd for Depth {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

#[derive(PartialEq, Clone)]
struct Stamp {
    country: String,
    price: f64,
}

struct Seat(u32);

impl fmt::Display for Seat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "seat {}", self.0)
    }
}

#[test]
fn limit_with_integers() {
    for low in -5..=5 {
        for high in low..=5 {
            for value in -8..=8 {
                let expected = if value < low { low } else if value > high { high } else { value };
                assert_eq!(limit(value, low, high), expected, "limit({value}, {low}, {high})");
            }
        }
    }
    assert_eq!(limit(255u8, 0, 200), 200, "limit(255, 0, 200) with the type u8");
    assert_eq!(limit(i64::MIN, -1, i64::MAX), -1, "limit(i64::MIN, -1, i64::MAX)");
}

#[test]
fn limit_with_other_types() {
    assert_eq!(limit(0.5, 1.5, 2.5), 1.5, "limit(0.5, 1.5, 2.5)");
    assert_eq!(limit(9.5, 1.5, 2.5), 2.5, "limit(9.5, 1.5, 2.5)");
    assert_eq!(limit(1.75, 1.5, 2.5), 1.75, "limit(1.75, 1.5, 2.5)");
    assert_eq!(limit("melon", "apple", "lemon"), "lemon", "limit(\"melon\", \"apple\", \"lemon\")");
    assert_eq!(limit(String::from("cat"), String::from("a"), String::from("d")), "cat", "limit with a String between the other two");
    assert_eq!(limit(Depth(7.0), Depth(1.0), Depth(5.0)).0, 5.0, "limit with a type that only has PartialOrd");
}

#[test]
fn without_repeats_keeps_the_first_of_each() {
    let cases: [(&[i32], &[i32]); 8] = [(&[], &[]), (&[4], &[4]), (&[4, 4], &[4]), (&[3, 1, 3, 2, 1], &[3, 1, 2]), (&[5, 5, 5, 1, 5], &[5, 1]), (&[1, 2, 3], &[1, 2, 3]), (&[0, -1, 0, i32::MIN, -1], &[0, -1, i32::MIN]), (&[9, 8, 7, 7, 8, 9], &[9, 8, 7])];
    for (items, expected) in cases {
        assert_eq!(without_repeats(items), expected, "without_repeats(&{items:?})");
    }
}

#[test]
fn without_repeats_with_other_types() {
    assert_eq!(without_repeats(&[0.5, 2.5, 0.5]), [0.5, 2.5], "without_repeats(&[0.5, 2.5, 0.5])");
    let names = ["Bo".to_string(), "Ada".to_string(), "Bo".to_string(), "bo".to_string(), String::new(), String::new()];
    assert_eq!(without_repeats(&names), ["Bo", "Ada", "bo", ""], "without_repeats(&{names:?})");
    let stamp = |country: &str, price: f64| Stamp { country: country.to_string(), price };
    let stamps = [stamp("Chad", 0.5), stamp("Peru", 0.5), stamp("Chad", 0.5), stamp("Chad", 1.5)];
    let mut left: Vec<String> = Vec::new();
    for stamp in without_repeats(&stamps) {
        left.push(format!("{} {}", stamp.country, stamp.price));
    }
    assert_eq!(left, ["Chad 0.5", "Peru 0.5", "Chad 1.5"], "without_repeats with a type that only has PartialEq and Clone");
}

#[test]
fn joined_puts_the_separator_between_the_items() {
    assert_eq!(joined(&[1, 2, 3], ", "), "1, 2, 3", "joined(&[1, 2, 3], \", \")");
    assert_eq!(joined(&[7], ", "), "7", "joined(&[7], \", \")");
    let none: [i32; 0] = [];
    assert_eq!(joined(&none, ", "), "", "joined with an empty slice");
    assert_eq!(joined(&[1, 2, 3], ""), "123", "joined(&[1, 2, 3], \"\")");
    assert_eq!(joined(&["a", "b"], " -> "), "a -> b", "joined(&[\"a\", \"b\"], \" -> \")");
}

#[test]
fn joined_with_other_types() {
    assert_eq!(joined(&["", "", ""], ","), ",,", "joined with three empty strings");
    assert_eq!(joined(&["a,", ",b", ","], ","), "a,,,b,,", "joined with items that contain the separator");
    assert_eq!(joined(&["x", "y", "x"], "/"), "x/y/x", "joined(&[\"x\", \"y\", \"x\"], \"/\")");
    assert_eq!(joined(&[0.5, 2.0], " "), "0.5 2", "joined(&[0.5, 2.0], \" \")");
    assert_eq!(joined(&['é', 'z'], "é"), "ééz", "joined(&['é', 'z'], \"é\")");
    assert_eq!(joined(&[Seat(4), Seat(9)], " and "), "seat 4 and seat 9", "joined with a type that only has Display");
}
