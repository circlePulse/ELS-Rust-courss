use exercise::{highest_total, rises};

// numbers from -1000 to 1000, in a mixed order
fn mixed(size: usize) -> Vec<i32> {
    (0..size as i32).map(|i| (i * 739 + 380) % 2001 - 1000).collect()
}

#[test]
fn rises_counts_the_days_with_more_water() {
    assert_eq!(rises(&[4, 7, 7, 5, 9]), 2, "rises(&[4, 7, 7, 5, 9])");
    assert_eq!(rises(&[1, 2, 3, 4]), 3, "rises(&[1, 2, 3, 4])");
    assert_eq!(rises(&[4, 3, 2, 1]), 0, "rises(&[4, 3, 2, 1])");
    assert_eq!(rises(&[-5, -4, -6]), 1, "rises(&[-5, -4, -6])");
    assert_eq!(rises(&[-1000, 1000, -1000]), 1, "rises(&[-1000, 1000, -1000])");
}

#[test]
fn rises_works_for_short_lists() {
    assert_eq!(rises(&[]), 0, "rises of an empty list");
    assert_eq!(rises(&[4]), 0, "rises(&[4])");
    assert_eq!(rises(&[4, 7]), 1, "rises(&[4, 7])");
    assert_eq!(rises(&[7, 4]), 0, "rises(&[7, 4])");
}

#[test]
fn rises_works_for_every_size() {
    for size in (0..=320).chain([500, 999, 1000]) {
        let list = mixed(size);
        let expected = (1..size).filter(|&i| list[i] > list[i - 1]).count();
        assert_eq!(rises(&list), expected, "rises of a list with {size} numbers");
        let up: Vec<i32> = (0..size as i32).collect();
        assert_eq!(rises(&up), size.saturating_sub(1), "rises of the numbers from 0 up, {size} of them");
        // the only rise is at the start, or at the end
        if size > 1 {
            let mut first = vec![5; size];
            first[0] = 4;
            assert_eq!(rises(&first), 1, "rises of a 4 and then only 5, {size} numbers");
            let mut last = vec![5; size];
            last[size - 1] = 6;
            assert_eq!(rises(&last), 1, "rises of only 5 and then a 6, {size} numbers");
        }
    }
}

#[test]
fn highest_total_finds_the_largest_total() {
    assert_eq!(highest_total(&[4, 7, 9, 2], 2), 16, "highest_total(&[4, 7, 9, 2], 2)");
    assert_eq!(highest_total(&[4, 7, 9, 2], 1), 9, "highest_total(&[4, 7, 9, 2], 1)");
    assert_eq!(highest_total(&[9, 1, 1, 9, 9], 3), 19, "highest_total(&[9, 1, 1, 9, 9], 3)");
}

#[test]
fn highest_total_looks_at_both_ends() {
    assert_eq!(highest_total(&[9, 8, 1, 1], 2), 17, "highest_total(&[9, 8, 1, 1], 2)");
    assert_eq!(highest_total(&[1, 1, 8, 9], 2), 17, "highest_total(&[1, 1, 8, 9], 2)");
    assert_eq!(highest_total(&[4, 7, 9, 2], 4), 22, "highest_total(&[4, 7, 9, 2], 4)");
    assert_eq!(highest_total(&[5], 1), 5, "highest_total(&[5], 1)");
}

#[test]
fn highest_total_can_be_below_zero() {
    assert_eq!(highest_total(&[-4, -2, -3], 2), -5, "highest_total(&[-4, -2, -3], 2)");
    assert_eq!(highest_total(&[-9], 1), -9, "highest_total(&[-9], 1)");
    assert_eq!(highest_total(&[-1000; 1000], 1000), -1_000_000, "highest_total of 1000 times -1000, all days");
}

#[test]
fn highest_total_works_for_every_size() {
    for size in (1..=40).chain([100, 255, 256, 257, 500, 1000]) {
        let list = mixed(size);
        for days in (1..=size).step_by(if size > 40 { size / 5 } else { 1 }).chain([size]) {
            let expected = list.windows(days).map(|part| part.iter().sum::<i32>()).max().unwrap();
            assert_eq!(highest_total(&list, days), expected, "highest_total for {size} numbers and {days} days");
        }
        // the best day is the first, or the last
        let mut one = vec![-7; size];
        one[0] = 3;
        assert_eq!(highest_total(&one, 1), 3, "highest_total for a 3 and then only -7, {size} numbers, 1 day");
        one[0] = -7;
        one[size - 1] = 3;
        assert_eq!(highest_total(&one, 1), 3, "highest_total for only -7 and then a 3, {size} numbers, 1 day");
    }
}
