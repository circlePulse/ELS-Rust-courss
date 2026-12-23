use exercise::{move_bags, swap_seats};

fn texts(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn swap_seats_exchanges_two_names() {
    let mut names = texts(&["Ada", "Bo", "Cy"]);
    let () = swap_seats(&mut names, 0, 2);
    assert_eq!(names, ["Cy", "Bo", "Ada"], "[\"Ada\", \"Bo\", \"Cy\"] after swap_seats with 0 and 2");
}

#[test]
fn swap_seats_with_the_same_seat_changes_nothing() {
    let mut names = texts(&["Ada", "Bo", "Cy"]);
    for seat in 0..3 {
        swap_seats(&mut names, seat, seat);
        assert_eq!(names, ["Ada", "Bo", "Cy"], "[\"Ada\", \"Bo\", \"Cy\"] after swap_seats with {seat} and {seat}");
    }
}

#[test]
fn swap_seats_works_for_any_two_seats() {
    for size in 1..=12 {
        for a in 0..size {
            for b in 0..size {
                let mut names: Vec<String> = (0..size).map(|seat| format!("name {seat}")).collect();
                let mut expected = names.clone();
                expected.swap(a, b);
                swap_seats(&mut names, a, b);
                assert_eq!(names, expected, "{size} names after swap_seats with {a} and {b}");
            }
        }
    }
}

#[test]
fn swap_seats_works_in_long_lists() {
    for size in [100, 255, 256, 257, 500, 1000] {
        for (a, b) in [(0, size - 1), (size - 1, 0), (size - 2, size - 1), (99, 1), (size / 2, size / 2)] {
            let mut names: Vec<String> = (0..size).map(|seat| format!("name {seat}")).collect();
            let mut expected = names.clone();
            expected.swap(a, b);
            swap_seats(&mut names, a, b);
            assert!(names == expected, "A list of {size} names is wrong after swap_seats with {a} and {b}. Only these two may change places.");
        }
    }
}

#[test]
fn swap_seats_keeps_every_name_as_it_is() {
    let odd = ["", " ", " edges ", "Ada", "Ada", "Zoë", "{a}", r"C:\new", "a\0b", "two\nlines"];
    for a in 0..odd.len() {
        for b in 0..odd.len() {
            let mut names = texts(&odd);
            let mut expected = names.clone();
            expected.swap(a, b);
            swap_seats(&mut names, a, b);
            assert_eq!(names, expected, "{odd:?} after swap_seats with {a} and {b}");
        }
    }
}

#[test]
fn move_bags_puts_them_on_top() {
    let mut bags = vec![3, 1, 2];
    let () = move_bags(&mut bags, 0, 2);
    assert_eq!(bags, [0, 1, 5], "[3, 1, 2] after move_bags from 0 to 2");
}

#[test]
fn move_bags_to_the_same_seat_changes_nothing() {
    for seat in 0..3 {
        let mut bags = vec![3, 1, 2];
        move_bags(&mut bags, seat, seat);
        assert_eq!(bags, [3, 1, 2], "[3, 1, 2] after move_bags from {seat} to {seat}");
    }
}

#[test]
fn move_bags_works_for_any_two_seats() {
    for size in 1..=12 {
        for from in 0..size {
            for to in 0..size {
                let before: Vec<i32> = (0..size as i32).map(|seat| seat * 3 % 7).collect();
                let mut expected = before.clone();
                if from != to {
                    expected[to] += expected[from];
                    expected[from] = 0;
                }
                let mut bags = before.clone();
                move_bags(&mut bags, from, to);
                assert_eq!(bags, expected, "{before:?} after move_bags from {from} to {to}");
            }
        }
    }
}

#[test]
fn move_bags_works_for_any_number_of_bags() {
    for count in 0..=1000 {
        for other in [0, 1, 255, 1000] {
            let mut bags = vec![other, 7, count];
            move_bags(&mut bags, 2, 0);
            assert_eq!(bags, [other + count, 7, 0], "[{other}, 7, {count}] after move_bags from 2 to 0");
        }
    }
}

#[test]
fn move_bags_works_in_long_lists() {
    for size in [100, 255, 256, 257, 500, 1000] {
        for (from, to) in [(0, size - 1), (size - 1, 0), (size - 2, size - 1), (99, 1), (size / 2, size / 2)] {
            let mut bags = vec![4; size];
            let mut expected = bags.clone();
            if from != to {
                expected[to] = 8;
                expected[from] = 0;
            }
            move_bags(&mut bags, from, to);
            assert!(bags == expected, "A list with 4 bags on each of {size} seats is wrong after move_bags from {from} to {to}.");
        }
    }
}
