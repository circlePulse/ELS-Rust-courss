use exercise::{crates_per_deck, multiples, running_total};

#[test]
fn multiples_are_in_order() {
    assert_eq!(multiples(3, 4), [3, 6, 9, 12], "multiples(3, 4)");
    assert_eq!(multiples(10, 2), [10, 20], "multiples(10, 2)");
    assert_eq!(multiples(1, 5), [1, 2, 3, 4, 5], "multiples(1, 5)");
}

#[test]
fn multiples_can_be_none() {
    assert_eq!(multiples(7, 0), [], "multiples(7, 0)");
}

#[test]
fn multiples_can_be_many() {
    let many = multiples(100, 100);
    assert_eq!(many.len(), 100, "the length of multiples(100, 100)");
    assert_eq!(many[0], 100, "the first value of multiples(100, 100)");
    assert_eq!(many[99], 10_000, "the last value of multiples(100, 100)");
    for i in 1..100 {
        assert_eq!(many[i] - many[i - 1], 100, "the step from position {i} - 1 to {i} in multiples(100, 100)");
    }
}

#[test]
fn running_total_adds_as_it_goes() {
    assert_eq!(running_total(vec![4, 7, 9]), [4, 11, 20], "running_total(vec![4, 7, 9])");
    assert_eq!(running_total(vec![5]), [5], "running_total(vec![5])");
}

#[test]
fn running_total_can_go_down() {
    assert_eq!(running_total(vec![10, -3, -8, 0, 1]), [10, 7, -1, -1, 0], "running_total(vec![10, -3, -8, 0, 1])");
    assert_eq!(running_total(vec![-1, -1, -1]), [-1, -2, -3], "running_total(vec![-1, -1, -1])");
}

#[test]
fn running_total_works_for_a_long_list() {
    let long = running_total(vec![1000; 1000]);
    assert_eq!(long.len(), 1000, "the length of running_total(vec![1000; 1000])");
    assert_eq!(long[499], 500_000, "position 499 of running_total(vec![1000; 1000])");
    assert_eq!(long[999], 1_000_000, "position 999 of running_total(vec![1000; 1000])");
}

#[test]
fn running_total_works_for_a_mixed_list() {
    // 1000 numbers that go up and down: 0, -7, 14, -21, 28 and so on
    let mut numbers = Vec::new();
    for i in 0..1000 {
        numbers.push(if i % 2 == 0 { i * 7 % 1000 } else { -(i * 7 % 1000) });
    }
    let totals = running_total(numbers.clone());
    assert_eq!(totals.len(), 1000, "the length of the running total of 1000 numbers");
    for i in 1..1000 {
        assert_eq!(totals[i] - totals[i - 1], numbers[i], "how much position {i} adds to the running total");
    }
}

#[test]
fn running_total_of_nothing_is_nothing() {
    assert_eq!(running_total(vec![]), [], "running_total(vec![])");
}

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
