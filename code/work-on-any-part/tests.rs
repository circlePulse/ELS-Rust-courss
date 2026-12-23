use exercise::{best_days, cut, raise, rises};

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
fn cut_gives_both_parts() {
    let list = vec![4, 7, 9, 12];
    let (front, back): (&[i32], &[i32]) = cut(&list, 1);
    assert_eq!(front, [4], "the first part of cut(&[4, 7, 9, 12], 1)");
    assert_eq!(back, [7, 9, 12], "the second part of cut(&[4, 7, 9, 12], 1)");
}

#[test]
fn cut_works_at_both_ends() {
    let list = vec![4, 7, 9, 12];
    let nothing: [i32; 0] = [];
    let (front, back): (&[i32], &[i32]) = cut(&list, 0);
    assert_eq!(front, nothing, "the first part of cut(&[4, 7, 9, 12], 0)");
    assert_eq!(back, [4, 7, 9, 12], "the second part of cut(&[4, 7, 9, 12], 0)");
    let (front, back): (&[i32], &[i32]) = cut(&list, 4);
    assert_eq!(front, [4, 7, 9, 12], "the first part of cut(&[4, 7, 9, 12], 4)");
    assert_eq!(back, nothing, "the second part of cut(&[4, 7, 9, 12], 4)");
    let (front, back): (&[i32], &[i32]) = cut(&[], 0);
    assert_eq!((front, back), (&nothing[..], &nothing[..]), "both parts of cut(&[], 0)");
}

#[test]
fn cut_works_everywhere() {
    for size in (0..=60).chain([100, 255, 256, 257, 500, 1000]) {
        let list = mixed(size);
        for at in (0..=size).step_by(if size > 60 { 9 } else { 1 }).chain([size]) {
            let (front, back): (&[i32], &[i32]) = cut(&list, at);
            assert_eq!(front, &list[..at], "the first part of cut for {size} numbers, at {at}");
            assert_eq!(back, &list[at..], "the second part of cut for {size} numbers, at {at}");
        }
    }
}

#[test]
fn best_days_finds_the_largest_total() {
    assert_eq!(best_days(&[4, 7, 9, 2], 2), 16, "best_days(&[4, 7, 9, 2], 2)");
    assert_eq!(best_days(&[4, 7, 9, 2], 1), 9, "best_days(&[4, 7, 9, 2], 1)");
    assert_eq!(best_days(&[9, 1, 1, 9, 9], 3), 19, "best_days(&[9, 1, 1, 9, 9], 3)");
}

#[test]
fn best_days_looks_at_both_ends() {
    assert_eq!(best_days(&[9, 8, 1, 1], 2), 17, "best_days(&[9, 8, 1, 1], 2)");
    assert_eq!(best_days(&[1, 1, 8, 9], 2), 17, "best_days(&[1, 1, 8, 9], 2)");
    assert_eq!(best_days(&[4, 7, 9, 2], 4), 22, "best_days(&[4, 7, 9, 2], 4)");
    assert_eq!(best_days(&[5], 1), 5, "best_days(&[5], 1)");
}

#[test]
fn best_days_can_be_below_zero() {
    assert_eq!(best_days(&[-4, -2, -3], 2), -5, "best_days(&[-4, -2, -3], 2)");
    assert_eq!(best_days(&[-9], 1), -9, "best_days(&[-9], 1)");
    assert_eq!(best_days(&[-1000; 1000], 1000), -1_000_000, "best_days of 1000 times -1000, all days");
}

#[test]
fn best_days_works_for_every_size() {
    for size in (1..=40).chain([100, 255, 256, 257, 500, 1000]) {
        let list = mixed(size);
        for days in (1..=size).step_by(if size > 40 { size / 5 } else { 1 }).chain([size]) {
            let expected = list.windows(days).map(|part| part.iter().sum::<i32>()).max().unwrap();
            assert_eq!(best_days(&list, days), expected, "best_days for {size} numbers and {days} days");
        }
        // the best day is the first, or the last
        let mut one = vec![-7; size];
        one[0] = 3;
        assert_eq!(best_days(&one, 1), 3, "best_days for a 3 and then only -7, {size} numbers, 1 day");
        one[0] = -7;
        one[size - 1] = 3;
        assert_eq!(best_days(&one, 1), 3, "best_days for only -7 and then a 3, {size} numbers, 1 day");
    }
}

#[test]
fn raise_changes_only_the_part() {
    let mut list = vec![4, 7, 9, 12];
    let () = raise(&mut list[1..3], 5); // it gives nothing back
    assert_eq!(list, [4, 12, 14, 12], "[4, 7, 9, 12] after raise(&mut list[1..3], 5)");
    raise(&mut list[..1], -4);
    assert_eq!(list, [0, 12, 14, 12], "[4, 12, 14, 12] after raise(&mut list[..1], -4)");
    raise(&mut list, 1);
    assert_eq!(list, [1, 13, 15, 13], "[0, 12, 14, 12] after raise(&mut list, 1)");
    raise(&mut list[4..], 100);
    assert_eq!(list, [1, 13, 15, 13], "[1, 13, 15, 13] after raise(&mut list[4..], 100)");
    let mut array = [1, 2, 3];
    raise(&mut array, 10);
    assert_eq!(array, [11, 12, 13], "the array [1, 2, 3] after raise(&mut array, 10)");
}

#[test]
fn raise_works_for_every_part() {
    for size in (0..=60).chain([100, 255, 256, 257, 500, 1000]) {
        let before = mixed(size);
        for (from, to) in [(0, size), (size / 3, size), (0, size / 2), (size / 3, size / 2), (size, size)] {
            for by in [-1000, -1, 0, 7, 1000] {
                let mut list = before.clone();
                raise(&mut list[from..to], by);
                let expected: Vec<i32> = (0..size).map(|i| if i >= from && i < to { before[i] + by } else { before[i] }).collect();
                assert_eq!(list, expected, "{size} numbers after raise(&mut list[{from}..{to}], {by})");
            }
        }
    }
}
