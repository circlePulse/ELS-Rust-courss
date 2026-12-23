use exercise::add_score;

fn check(before: &[i32], new: i32) {
    let record = *before.iter().max().unwrap();
    let expected = if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") };
    let mut scores = before.to_vec();
    let text: String = add_score(&mut scores, new);
    if before.len() < 12 {
        assert_eq!(text, expected, "the result of add_score for {before:?} and {new}");
        assert_eq!(scores, [before, &[new]].concat(), "{before:?} after add_score with {new}");
    } else {
        assert_eq!(text, expected, "the result of add_score for a list of {} numbers, with the record {record}, and {new}", before.len());
        assert!(scores == [before, &[new]].concat(), "A list of {} numbers is wrong after add_score with {new}. It should have the same numbers as before, and then the new one.", before.len());
    }
}

#[test]
fn says_when_the_record_is_beaten() {
    assert_eq!(add_score(&mut vec![25, 41, 7], 50), "50 beats the record of 41", "the result of add_score for [25, 41, 7] and 50");
}

#[test]
fn says_when_the_record_stays() {
    assert_eq!(add_score(&mut vec![25, 41, 7], 30), "30, the record stays 41", "the result of add_score for [25, 41, 7] and 30");
}

#[test]
fn the_record_stays_when_it_is_only_equalled() {
    assert_eq!(add_score(&mut vec![25, 41, 7], 41), "41, the record stays 41", "the result of add_score for [25, 41, 7] and 41");
}

#[test]
fn the_new_points_go_to_the_end() {
    for new in [50, 30, 41] {
        let mut scores = vec![25, 41, 7];
        add_score(&mut scores, new);
        assert_eq!(scores, [25, 41, 7, new], "[25, 41, 7] after add_score with {new}");
    }
}

#[test]
fn works_for_all_points() {
    for new in 0..=1000 {
        for before in [vec![0], vec![1000], vec![500, 499], vec![3, 254, 255], vec![256, 100, 256], vec![900, 3, 500]] {
            check(&before, new);
        }
    }
}

#[test]
fn finds_the_record_at_every_place() {
    for size in [1usize, 2, 3, 10, 100, 255, 256, 257, 500, 1000] {
        for place in [0, 1, size / 2, size.saturating_sub(2), size - 1] {
            let mut before = vec![5; size];
            before[place.min(size - 1)] = 700;
            for new in [699, 700, 701] {
                check(&before, new);
            }
        }
    }
}

#[test]
fn works_when_the_list_has_spare_room() {
    let mut scores = Vec::with_capacity(100);
    scores.push(4);
    assert_eq!(add_score(&mut scores, 9), "9 beats the record of 4", "the result of add_score for [4] and 9");
    assert_eq!(scores, [4, 9], "[4] after add_score with 9");
}

#[test]
fn several_scores_can_be_added() {
    let mut scores = vec![0];
    for new in 1..=300 {
        assert_eq!(add_score(&mut scores, new), format!("{new} beats the record of {}", new - 1), "the result when {new} is added to the numbers from 0 to {}", new - 1);
        assert_eq!(add_score(&mut scores, 0), format!("0, the record stays {new}"), "the result when 0 is added and the record is {new}");
    }
    assert_eq!(scores.len(), 601, "the length of the list after 600 calls");
}
