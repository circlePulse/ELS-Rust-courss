use exercise::{largest_divisor, meet_again};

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
            assert!(time > 0 && time % a == 0 && time % b == 0, "after meet_again({a}, {b}) minutes both ferries should leave, but the function returned {time}");
            all += time;
        }
    }
    assert_eq!(all, 3_963_902, "the waits for 2 400 pairs of ferries, added up");
}
