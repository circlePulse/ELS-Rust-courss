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
}

#[test]
fn countdown_works_for_every_number_up_to_100() {
    for from in 0..=100 {
        let text = countdown(from);
        // cut the text at every space
        let mut parts = text.split(' ');
        let mut expected = from;
        while expected > 0 {
            assert_eq!(parts.next(), Some(expected.to_string().as_str()), "a part of countdown({from}), which gave: {text}");
            expected -= 1;
        }
        assert_eq!(parts.next(), Some("Go!"), "the last part of countdown({from}), which gave: {text}");
        assert_eq!(parts.next(), None, "what comes after Go! in countdown({from}), which gave: {text}");
    }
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
fn bar_works_for_every_width_up_to_50() {
    for width in 1..=50 {
        for filled in 0..=width {
            let text = bar(filled, width);
            let rest = width - filled;
            let brackets = text.len() == width + 2 && text.starts_with('[') && text.ends_with(']');
            let marks = text.matches('#').count() == filled && text.matches('-').count() == rest;
            let right = brackets && marks && !text.contains("-#");
            assert!(right, "bar({filled}, {width}) should have {filled} times # and then {rest} times - between square brackets, but this is what it gave: {text}");
        }
    }
}
