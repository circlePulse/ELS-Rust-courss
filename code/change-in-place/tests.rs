use exercise::{pour, swap};

#[test]
fn swap_exchanges_two_numbers() {
    let (mut a, mut b) = (3, 8);
    swap(&mut a, &mut b);
    assert_eq!((a, b), (8, 3), "a and b after a = 3, b = 8 and swap(&mut a, &mut b)");
    swap(&mut a, &mut b);
    assert_eq!((a, b), (3, 8), "a and b after swapping them back");
}

#[test]
fn swap_works_for_any_two_numbers() {
    let mut numbers: Vec<i32> = (-300..=300).collect();
    numbers.extend([i32::MIN, i32::MIN + 1, -2_000_000_000, -65_537, 16_777_217, 2_000_000_000, i32::MAX - 1, i32::MAX]);
    for &first in &numbers {
        for second in [first, i32::MIN, -65_537, -1, 0, 1, 16_777_217, i32::MAX] {
            let (mut a, mut b) = (first, second);
            swap(&mut a, &mut b);
            assert_eq!((a, b), (second, first), "a and b after a = {first}, b = {second} and swap(&mut a, &mut b)");
            swap(&mut a, &mut b);
            assert_eq!((a, b), (first, second), "a and b after a = {second}, b = {first} and swap(&mut a, &mut b)");
        }
    }
}

#[test]
fn pour_moves_everything() {
    let (mut a, mut b) = (3, 8);
    let () = pour(&mut a, &mut b); // it returns nothing
    assert_eq!((a, b), (0, 11), "a and b after a = 3, b = 8 and pour(&mut a, &mut b)");
    pour(&mut b, &mut a);
    assert_eq!((a, b), (11, 0), "a and b after pouring everything back with pour(&mut b, &mut a)");
}

#[test]
fn pour_works_for_all_amounts() {
    for first in (0..=130).chain([255, 256, 500, 999, 1000]) {
        for second in [0, 1, 2, 7, 99, 100, 255, 256, 500, 999, 1000] {
            let (mut a, mut b) = (first, second);
            pour(&mut a, &mut b);
            assert_eq!((a, b), (0, first + second), "a and b after a = {first}, b = {second} and pour(&mut a, &mut b)");
        }
    }
}
