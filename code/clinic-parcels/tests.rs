use exercise::split_heavy;

fn check(before: Vec<i32>) {
    let mut expected: Vec<i32> = before.iter().map(|&w| if w > 20 { w - w / 2 } else { w }).collect();
    expected.extend(before.iter().filter(|&&w| w > 20).map(|w| w / 2));
    let after: Vec<i32> = split_heavy(before.clone());
    if before.len() < 12 {
        assert_eq!(after, expected, "split_heavy for {before:?}");
    } else {
        assert!(after == expected, "The result is wrong for a list of {} parcels. It has {} parcels, and it should have {}.", before.len(), after.len(), expected.len());
    }
}

#[test]
fn splits_the_example() {
    assert_eq!(split_heavy(vec![41, 5, 100]), [21, 5, 50, 20, 50], "split_heavy for [41, 5, 100]");
}

#[test]
fn leaves_light_parcels_alone() {
    assert_eq!(split_heavy(vec![5, 0, 19]), [5, 0, 19], "split_heavy for [5, 0, 19]");
    assert_eq!(split_heavy(vec![20]), [20], "split_heavy for [20]");
    assert_eq!(split_heavy(vec![]), [0; 0], "split_heavy for an empty list");
}

#[test]
fn never_splits_a_parcel_twice() {
    assert_eq!(split_heavy(vec![100]), [50, 50], "split_heavy for [100]");
    assert_eq!(split_heavy(vec![1000, 3]), [500, 3, 500], "split_heavy for [1000, 3]");
}

#[test]
fn works_for_every_weight() {
    for weight in 0..=1000 {
        check(vec![weight]);
        check(vec![7, weight, 21]);
        check(vec![weight, weight]);
    }
}

#[test]
fn works_for_every_size() {
    for size in (0..=130).chain([199, 200, 254, 255, 256, 257, 500, 999, 1000]) {
        check((0..size).map(|i| i * 37 % 101).collect());
        check(vec![99; size as usize]);
        check(vec![20; size as usize]);
    }
}

#[test]
fn finds_a_heavy_parcel_at_every_place() {
    for size in [2, 3, 100, 256, 1000] {
        for place in [0, 1, size / 2, size - 1] {
            let mut parcels = vec![1; size];
            parcels[place] = 90;
            check(parcels);
        }
    }
}

#[test]
fn works_when_the_list_has_spare_room() {
    let mut parcels = Vec::with_capacity(100);
    parcels.extend([30, 40]);
    assert_eq!(split_heavy(parcels), [15, 20, 15, 20], "split_heavy for [30, 40]");
}
