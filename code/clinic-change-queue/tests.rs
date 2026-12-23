use exercise::change_queue;

fn queue(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn check(left: &[&str], right: &[&str], index: usize, left_after: &[&str], right_after: &[&str]) {
    let mut from = queue(left);
    let mut to = queue(right);
    let () = change_queue(&mut from, &mut to, index);
    assert_eq!(from, left_after, "the first queue after change_queue for {left:?}, {right:?} and index {index}");
    assert_eq!(to, right_after, "the second queue after change_queue for {left:?}, {right:?} and index {index}");
}

#[test]
fn moves_one_person() {
    check(&["Ada", "Bo", "Cy"], &["Dee"], 1, &["Ada", "Cy"], &["Dee", "Bo"]);
    check(&["Ada", "Bo", "Cy"], &["Dee"], 0, &["Bo", "Cy"], &["Dee", "Ada"]);
    check(&["Ada", "Bo", "Cy"], &["Dee", "Eli"], 2, &["Ada", "Bo"], &["Dee", "Eli", "Cy"]);
}

#[test]
fn the_other_queue_can_be_empty() {
    check(&["Ada", "Bo"], &[], 0, &["Bo"], &["Ada"]);
    check(&["Ada"], &[], 0, &[], &["Ada"]);
}

#[test]
fn an_index_out_of_bounds_changes_nothing() {
    for index in [3, 4, 100, 256, usize::MAX] {
        check(&["Ada", "Bo", "Cy"], &["Dee"], index, &["Ada", "Bo", "Cy"], &["Dee"]);
    }
    for index in [0, 1, 7] {
        check(&[], &["Dee", "Eli"], index, &[], &["Dee", "Eli"]);
        check(&[], &[], index, &[], &[]);
    }
}

#[test]
fn any_name_stays_as_it_is() {
    let odd = ["", "Ada", " ", " edges ", "Ada", "two\nlines", "{name}", r"C:\new", "a\0b", "Zoë", "名前"];
    for index in 0..odd.len() {
        let mut left = odd.to_vec();
        let mut right = odd.to_vec();
        right.push(left.remove(index));
        check(&odd, &odd, index, &left, &right);
    }
}

#[test]
fn works_for_every_size() {
    for size in [1usize, 2, 3, 4, 7, 10, 100, 255, 256, 257, 500, 1000] {
        for other in [0, 1, 256, 1000] {
            for index in [0, 1, size / 2, size - 1, size, size + 1] {
                let mut from: Vec<String> = (0..size).map(|n| format!("Left {n}")).collect();
                let mut to: Vec<String> = (0..other).map(|n| format!("Right {n}")).collect();
                let (mut left, mut right) = (from.clone(), to.clone());
                if index < size {
                    right.push(left.remove(index));
                }
                change_queue(&mut from, &mut to, index);
                assert!(from == left, "The first queue is wrong after change_queue with index {index}. It had {size} people, and the second queue had {other}.");
                assert!(to == right, "The second queue is wrong after change_queue with index {index}. It had {other} people, and the first queue had {size}.");
            }
        }
    }
}

#[test]
fn there_and_back() {
    let mut left = queue(&["Ada", "Bo"]);
    let mut right = queue(&["Cy"]);
    change_queue(&mut left, &mut right, 0);
    change_queue(&mut right, &mut left, 0);
    change_queue(&mut left, &mut right, 5);
    assert_eq!(left, ["Bo", "Cy"], "the first queue after Ada went over and Cy came back");
    assert_eq!(right, ["Ada"], "the second queue after Ada went over and Cy came back");
}
