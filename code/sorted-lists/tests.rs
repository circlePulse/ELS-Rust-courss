use exercise::{join_queue, median, next_number};

const MEDIANS: [(&[i32], i32); 16] = [
    (&[9, 4, 7], 7), (&[4, 7, 9], 7), (&[9, 7, 4], 7), (&[5], 5), (&[9, 4], 4), (&[4, 9], 4), (&[12, 4, 9, 7], 7),
    (&[-3, 8, -10], -3), (&[-1, -2, -3, -4], -3), (&[0, 0, 5], 0), (&[7, 7, 1, 7], 7), (&[1, 100, 2, 99, 3], 3),
    (&[1000, -1000], -1000), (&[-1000, 1000, 0], 0), (&[10, 9, 8, 1, 2, 3], 3), (&[6, 6], 6),
];

#[test]
fn median_is_the_level_in_the_middle() {
    for (levels, expected) in MEDIANS {
        let result: Option<i32> = median(levels);
        assert_eq!(result, Some(expected), "median of {levels:?}");
    }
}

#[test]
fn median_without_levels() {
    assert_eq!(median(&[]), None, "median of an empty list");
}

#[test]
fn median_works_for_every_length() {
    for size in [1usize, 2, 3, 4, 5, 99, 100, 255, 256, 257, 999, 1000] {
        // 0, 1, 2 and so on, in a mixed order
        let step = 7;
        let mut levels: Vec<i32> = (0..size as i32).collect();
        for i in 0..size {
            levels.swap(i, (i * step) % size);
        }
        assert_eq!(median(&levels), Some((size as i32 - 1) / 2), "median of the levels from 0 to {}, in a mixed order", size - 1);
    }
}

#[test]
fn median_leaves_the_list_as_it_is() {
    let levels = vec![9, 4, 7];
    median(&levels);
    assert_eq!(levels, [9, 4, 7], "the levels after median");
    assert_eq!(median(&levels[..2]), Some(4), "median of the first two of [9, 4, 7]");
}

#[test]
fn join_queue_adds_at_the_end() {
    let mut queue = vec![31, 12];
    let joined: bool = join_queue(&mut queue, 7, false);
    assert!(joined, "join_queue of 7, which isn't in the queue, should return true");
    assert_eq!(queue, [31, 12, 7], "the queue after 7 joined, not urgent");
}

#[test]
fn join_queue_puts_urgent_numbers_first() {
    let mut queue = vec![31, 12];
    assert!(join_queue(&mut queue, 7, true), "join_queue of 7, which isn't in the queue, should return true");
    assert_eq!(queue, [7, 31, 12], "the queue after 7 joined, urgent");
    assert!(join_queue(&mut queue, 40, true), "join_queue of 40, which isn't in the queue, should return true");
    assert_eq!(queue, [40, 7, 31, 12], "the queue after 40 joined too, urgent");
}

#[test]
fn join_queue_refuses_a_number_that_is_there() {
    for urgent in [false, true] {
        for number in [31, 12, 7] {
            let mut queue = vec![31, 12, 7];
            assert!(!join_queue(&mut queue, number, urgent), "join_queue of {number}, which is in the queue, should return false");
            assert_eq!(queue, [31, 12, 7], "the queue after {number} tried to join again, with urgent = {urgent}");
        }
    }
}

#[test]
fn join_queue_works_with_an_empty_queue() {
    for urgent in [false, true] {
        for number in [0, 1, 7, u32::MAX] {
            let mut queue = Vec::new();
            assert!(join_queue(&mut queue, number, urgent), "join_queue of {number} with an empty queue should return true");
            assert_eq!(queue, [number], "the queue after {number} joined an empty one, with urgent = {urgent}");
        }
    }
}

#[test]
fn join_queue_works_with_a_long_queue() {
    let mut queue = Vec::new();
    for number in 1..=300 {
        assert!(join_queue(&mut queue, number, false), "join_queue of {number}, which isn't in the queue, should return true");
        assert!(!join_queue(&mut queue, number, number % 2 == 0), "join_queue of {number} a second time should return false");
    }
    let expected: Vec<u32> = (1..=300).collect();
    assert!(queue == expected, "After the numbers from 1 to 300 joined one by one, they should be in this order.");
}

#[test]
fn next_number_is_one_more_than_the_last() {
    for (numbers, expected) in [(&[1, 2, 3][..], 4), (&[1], 2), (&[5, 9], 10), (&[9, 5], 6), (&[0], 1), (&[40, 7, 31], 32), (&[7, 7], 8), (&[1, 2, 999], 1000)] {
        let next: u32 = next_number(numbers);
        assert_eq!(next, expected, "next_number of {numbers:?}");
    }
    let long: Vec<u32> = (100..1100).collect();
    assert_eq!(next_number(&long), 1100, "next_number of the numbers from 100 to 1099");
}

#[test]
fn next_number_starts_with_1() {
    assert_eq!(next_number(&[]), 1, "next_number of an empty list");
}
