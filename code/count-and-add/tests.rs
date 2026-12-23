use exercise::{digit_sum, largest_divisor, meet_again, steps_to_one};

#[test]
fn digit_sum_adds_every_digit() {
    assert_eq!(digit_sum(472), 13, "digit_sum(472)");
    assert_eq!(digit_sum(7), 7, "digit_sum(7)");
    assert_eq!(digit_sum(99), 18, "digit_sum(99)");
}

#[test]
fn digit_sum_copes_with_zeros() {
    assert_eq!(digit_sum(0), 0, "digit_sum(0)");
    assert_eq!(digit_sum(500), 5, "digit_sum(500)");
    assert_eq!(digit_sum(10203), 6, "digit_sum(10203)");
}

#[test]
fn digit_sum_works_for_the_largest_number() {
    assert_eq!(digit_sum(4_294_967_295), 57, "digit_sum(4_294_967_295)");
    assert_eq!(digit_sum(16_777_217), 38, "digit_sum(16_777_217)");
}

#[test]
fn digit_sum_works_for_every_small_number() {
    let mut all = 0;
    for n in 0..=9999 {
        all += digit_sum(n);
    }
    assert_eq!(all, 180_000, "the digit sums of 0 to 9999, added up");
}

#[test]
fn steps_to_one_follows_the_example() {
    assert_eq!(steps_to_one(6), 8, "steps_to_one(6)");
}

#[test]
fn steps_to_one_needs_no_step_for_1() {
    assert_eq!(steps_to_one(1), 0, "steps_to_one(1)");
}

#[test]
fn steps_to_one_works_for_other_numbers() {
    assert_eq!(steps_to_one(2), 1, "steps_to_one(2)");
    assert_eq!(steps_to_one(3), 7, "steps_to_one(3)");
    assert_eq!(steps_to_one(27), 111, "steps_to_one(27)");
    assert_eq!(steps_to_one(10_000), 29, "steps_to_one(10_000)");
}

#[test]
fn steps_to_one_copes_with_large_numbers_on_the_way() {
    assert_eq!(steps_to_one(703), 170, "steps_to_one(703)");
    assert_eq!(steps_to_one(9663), 184, "steps_to_one(9663)");
}

#[test]
fn steps_to_one_can_take_long() {
    assert_eq!(steps_to_one(6171), 261, "steps_to_one(6171)");
}

#[test]
fn steps_to_one_works_for_every_number_up_to_10_000() {
    let mut all = 0;
    for n in 1..=10_000 {
        all += steps_to_one(n);
    }
    assert_eq!(all, 849_666, "the steps for 1 to 10 000, added up");
}

#[test]
fn every_call_starts_afresh() {
    assert_eq!(steps_to_one(6), 8, "steps_to_one(6)");
    assert_eq!(steps_to_one(3), 7, "steps_to_one(3), after steps_to_one(6)");
}

#[test]
fn largest_divisor_finds_the_largest() {
    assert_eq!(largest_divisor(12), 6, "largest_divisor(12)");
    assert_eq!(largest_divisor(15), 5, "largest_divisor(15)");
    assert_eq!(largest_divisor(49), 7, "largest_divisor(49)");
    assert_eq!(largest_divisor(1000), 500, "largest_divisor(1000)");
}

#[test]
fn largest_divisor_can_be_1() {
    for n in [2, 3, 5, 7, 11, 97, 997] {
        assert_eq!(largest_divisor(n), 1, "largest_divisor({n})");
    }
}

#[test]
fn largest_divisor_is_smaller_than_the_number() {
    for n in 2..=1000 {
        let divisor = largest_divisor(n);
        assert!(divisor < n, "largest_divisor({n}) should be smaller than {n}, but it is {divisor}");
    }
}

#[test]
fn largest_divisor_works_for_every_number_up_to_1000() {
    let mut all = 0;
    for n in 2..=1000 {
        let divisor = largest_divisor(n);
        assert!(divisor > 0 && n % divisor == 0, "{n} should be divisible by largest_divisor({n}), but that is {divisor}");
        all += divisor;
    }
    assert_eq!(all, 165_279, "the largest divisors of 2 to 1000, added up");
}

#[test]
fn meet_again_finds_the_first_time() {
    assert_eq!(meet_again(4, 6), 12, "meet_again(4, 6)");
    assert_eq!(meet_again(6, 4), 12, "meet_again(6, 4)");
    assert_eq!(meet_again(15, 20), 60, "meet_again(15, 20)");
    assert_eq!(meet_again(3, 5), 15, "meet_again(3, 5)");
}

#[test]
fn meet_again_can_be_the_first_departure() {
    assert_eq!(meet_again(10, 10), 10, "meet_again(10, 10)");
    assert_eq!(meet_again(10, 30), 30, "meet_again(10, 30)");
    assert_eq!(meet_again(30, 10), 30, "meet_again(30, 10)");
    assert_eq!(meet_again(1, 7), 7, "meet_again(1, 7)");
    assert_eq!(meet_again(1, 1), 1, "meet_again(1, 1)");
}

#[test]
fn meet_again_works_for_long_waits() {
    assert_eq!(meet_again(99, 100), 9900, "meet_again(99, 100)");
    assert_eq!(meet_again(97, 89), 8633, "meet_again(97, 89)");
    let mut all = 0;
    for a in 1..=100 {
        for b in [1, 2, 3, 4, 6, 9, 12, 25, 26, 36, 39, 48, 50, 51, 57, 64, 75, 90, 91, 96, 97, 98, 99, 100] {
            let time = meet_again(a, b);
            assert!(time > 0 && time % a == 0 && time % b == 0, "after meet_again({a}, {b}) minutes both ferries should leave, but the function gives back {time}");
            all += time;
        }
    }
    assert_eq!(all, 3_963_902, "the waits for 2 400 pairs of ferries, added up");
}
