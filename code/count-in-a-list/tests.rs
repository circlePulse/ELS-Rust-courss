use exercise::crates_per_deck;

// "decks" is a list of the type Vec<usize>, and the result has the type Vec<i32>
fn count(decks: &[usize]) -> Vec<i32> {
    crates_per_deck(decks.to_vec())
}

#[test]
fn crates_per_deck_counts_each_deck() {
    assert_eq!(count(&[2, 0, 2]), [1, 0, 2], "crates_per_deck(vec![2, 0, 2])");
    assert_eq!(count(&[0, 1, 2, 2, 1, 2]), [1, 2, 3], "crates_per_deck(vec![0, 1, 2, 2, 1, 2])");
}

#[test]
fn every_deck_has_a_place() {
    assert_eq!(count(&[0]), [1, 0, 0], "crates_per_deck(vec![0])");
    assert_eq!(count(&[1, 1]), [0, 2, 0], "crates_per_deck(vec![1, 1])");
    assert_eq!(count(&[2]), [0, 0, 1], "crates_per_deck(vec![2])");
}

#[test]
fn crates_per_deck_of_nothing_is_three_zeros() {
    assert_eq!(count(&[]), [0, 0, 0], "crates_per_deck(vec![])");
}

#[test]
fn crates_per_deck_works_for_every_size() {
    let mut decks = Vec::new();
    let (mut lowest, mut middle, mut top) = (0, 0, 0);
    for i in 0..1000 {
        match i * 7 % 10 {
            0..=1 => { decks.push(0); lowest += 1 }
            2..=4 => { decks.push(1); middle += 1 }
            _ => { decks.push(2); top += 1 }
        }
        if i < 320 || i == 999 {
            assert_eq!(count(&decks), [lowest, middle, top], "crates_per_deck of {} crates", decks.len());
        }
    }
    for deck in 0..3 {
        let mut expected = [0, 0, 0];
        expected[deck] = 1000;
        assert_eq!(count(&vec![deck; 1000]), expected, "crates_per_deck of 1000 crates that are all on deck {deck}");
    }
}

#[test]
fn crates_per_deck_starts_afresh_each_time() {
    assert_eq!(count(&[1, 1, 2]), [0, 2, 1], "crates_per_deck(vec![1, 1, 2])");
    assert_eq!(count(&[1, 1, 2]), [0, 2, 1], "crates_per_deck(vec![1, 1, 2]), the second time");
}
