use exercise::{bar, countdown};

#[test]
fn countdown_counts_down_to_go() {
    assert_eq!(countdown(3), "3 2 1 Go!", "countdown(3)");
    assert_eq!(countdown(1), "1 Go!", "countdown(1)");
}

#[test]
fn countdown_from_0_is_only_go() {
    assert_eq!(countdown(0), "Go!", "countdown(0)");
}

#[test]
fn countdown_works_with_longer_numbers() {
    assert_eq!(countdown(12), "12 11 10 9 8 7 6 5 4 3 2 1 Go!", "countdown(12)");
    let long = countdown(100);
    assert!(long.starts_with("100 99 98 "), "countdown(100) starts with 100 99 98, but this is what it gave: {long}");
    assert!(long.ends_with(" 3 2 1 Go!"), "countdown(100) ends with 3 2 1 Go!, but this is what it gave: {long}");
}

#[test]
fn bar_shows_both_parts() {
    assert_eq!(bar(3, 5), "[###--]", "bar(3, 5)");
    assert_eq!(bar(1, 2), "[#-]", "bar(1, 2)");
    assert_eq!(bar(2, 10), "[##--------]", "bar(2, 10)");
}

#[test]
fn bar_can_be_empty_or_full() {
    assert_eq!(bar(0, 3), "[---]", "bar(0, 3)");
    assert_eq!(bar(4, 4), "[####]", "bar(4, 4)");
    assert_eq!(bar(1, 1), "[#]", "bar(1, 1)");
}

#[test]
fn bar_can_be_long() {
    let long = bar(20, 50);
    assert_eq!(long.len(), 52, "the length of bar(20, 50)");
    assert!(long.starts_with("[####################-"), "bar(20, 50) begins with 20 marks, but this is what it gave: {long}");
    assert!(long.ends_with("-]"), "bar(20, 50) ends with -], but this is what it gave: {long}");
}
