use exercise::{multiples, running_total};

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
