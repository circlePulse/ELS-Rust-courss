use exercise::{corrected, limit_all, raise_all};

// numbers from -1000 to 1000, in a mixed order
fn mixed(size: i32) -> Vec<i32> {
    (0..size).map(|i| i * 739 % 2001 - 1000).collect()
}

#[test]
fn raise_all_changes_the_list_itself() {
    let mut depths = vec![4, 7, 9];
    raise_all(&mut depths, 2);
    assert_eq!(depths, [6, 9, 11], "[4, 7, 9] after raise_all with 2");
    raise_all(&mut depths, 2);
    assert_eq!(depths, [8, 11, 13], "[4, 7, 9] after raise_all with 2, twice");
    raise_all(&mut depths, -10);
    assert_eq!(depths, [-2, 1, 3], "[8, 11, 13] after raise_all with -10");
}

#[test]
fn raise_all_works_for_every_amount() {
    for by in -1000..=1000 {
        let mut depths = vec![-1000, -1, 0, 1, 5, 5, 1000];
        raise_all(&mut depths, by);
        assert_eq!(depths, [by - 1000, by - 1, by, by + 1, by + 5, by + 5, by + 1000], "[-1000, -1, 0, 1, 5, 5, 1000] after raise_all with {by}");
    }
}

#[test]
fn raise_all_works_for_every_size() {
    for size in (0..=320).chain([999, 1000]) {
        let before = mixed(size);
        let mut depths = before.clone();
        raise_all(&mut depths, 7);
        let expected: Vec<i32> = before.iter().map(|depth| depth + 7).collect();
        assert_eq!(depths, expected, "a Vec of {size} numbers after raise_all with 7");
    }
}

#[test]
fn limit_all_lowers_what_is_too_high() {
    let mut depths = vec![4, 12, 9, 30];
    limit_all(&mut depths, 10);
    assert_eq!(depths, [4, 10, 9, 10], "[4, 12, 9, 30] after limit_all with 10");
    limit_all(&mut depths, 9);
    assert_eq!(depths, [4, 9, 9, 9], "[4, 10, 9, 10] after limit_all with 9");
    limit_all(&mut depths, 50);
    assert_eq!(depths, [4, 9, 9, 9], "[4, 9, 9, 9] after limit_all with 50");
}

#[test]
fn limit_all_works_for_every_limit() {
    let before = mixed(300);
    for highest in -1000..=1000 {
        let mut depths = before.clone();
        depths.push(highest);
        limit_all(&mut depths, highest);
        let mut expected: Vec<i32> = before.iter().map(|&depth| if depth > highest { highest } else { depth }).collect();
        expected.push(highest);
        assert_eq!(depths, expected, "a Vec of 301 numbers from -1000 to 1000 after limit_all with {highest}");
    }
}

#[test]
fn limit_all_works_for_every_size() {
    for size in (0..=320).chain([999, 1000]) {
        let before = mixed(size);
        let mut depths = before.clone();
        limit_all(&mut depths, 5);
        let expected: Vec<i32> = before.iter().map(|&depth| if depth > 5 { 5 } else { depth }).collect();
        assert_eq!(depths, expected, "a Vec of {size} numbers after limit_all with 5");
    }
}

#[test]
fn corrected_does_the_steps_in_order() {
    assert_eq!(corrected(vec![4, 48, 60]), [11, 99, 100], "corrected(vec![4, 48, 60])");
    assert_eq!(corrected(vec![0, -5, 49]), [3, -7, 100], "corrected(vec![0, -5, 49])");
}

#[test]
fn corrected_works_for_every_number() {
    for depth in -400..=400 {
        let expected = if depth > 48 { 100 } else { depth + depth + 3 };
        assert_eq!(corrected(vec![depth]), [expected], "corrected(vec![{depth}])");
    }
}

#[test]
fn corrected_works_for_every_size() {
    for size in (0..=320).chain([999, 1000]) {
        let before: Vec<i32> = mixed(size).iter().map(|depth| depth * 2 / 5).collect(); // from -400 to 400
        let expected: Vec<i32> = before.iter().map(|&depth| if depth > 48 { 100 } else { depth + depth + 3 }).collect();
        assert_eq!(corrected(before), expected, "corrected for a Vec of {size} numbers");
        assert_eq!(corrected(vec![-7; size as usize]), vec![-11; size as usize], "corrected for a Vec of {size} times -7");
    }
}
