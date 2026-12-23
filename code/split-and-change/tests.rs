use exercise::{add_to_all, cut};

// numbers from -1000 to 1000, in a mixed order
fn mixed(size: usize) -> Vec<i32> {
    (0..size as i32).map(|i| (i * 739 + 380) % 2001 - 1000).collect()
}

#[test]
fn cut_returns_both_parts() {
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
fn add_to_all_changes_only_the_slice() {
    let mut list = vec![4, 7, 9, 12];
    let () = add_to_all(&mut list[1..3], 5); // it returns nothing
    assert_eq!(list, [4, 12, 14, 12], "[4, 7, 9, 12] after add_to_all(&mut list[1..3], 5)");
    add_to_all(&mut list[..1], -4);
    assert_eq!(list, [0, 12, 14, 12], "[4, 12, 14, 12] after add_to_all(&mut list[..1], -4)");
    add_to_all(&mut list, 1);
    assert_eq!(list, [1, 13, 15, 13], "[0, 12, 14, 12] after add_to_all(&mut list, 1)");
    add_to_all(&mut list[4..], 100);
    assert_eq!(list, [1, 13, 15, 13], "[1, 13, 15, 13] after add_to_all(&mut list[4..], 100)");
    let mut array = [1, 2, 3];
    add_to_all(&mut array, 10);
    assert_eq!(array, [11, 12, 13], "the array [1, 2, 3] after add_to_all(&mut array, 10)");
}

#[test]
fn add_to_all_works_for_every_part() {
    for size in (0..=60).chain([100, 255, 256, 257, 500, 1000]) {
        let before = mixed(size);
        for (from, to) in [(0, size), (size / 3, size), (0, size / 2), (size / 3, size / 2), (size, size)] {
            for by in [-1000, -1, 0, 7, 1000] {
                let mut list = before.clone();
                add_to_all(&mut list[from..to], by);
                let expected: Vec<i32> = (0..size).map(|i| if i >= from && i < to { before[i] + by } else { before[i] }).collect();
                assert_eq!(list, expected, "{size} numbers after add_to_all(&mut list[{from}..{to}], {by})");
            }
        }
    }
}
