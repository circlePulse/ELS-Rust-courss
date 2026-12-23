use exercise::{digit_sum, steps_to_one};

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
