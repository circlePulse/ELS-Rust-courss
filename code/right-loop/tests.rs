mod track;
use exercise::{Ticket, days_above, into_names, number_tickets};

fn tickets(names: &[&str]) -> Vec<Ticket> {
    names.iter().map(|name| Ticket { name: name.to_string(), number: 0 }).collect()
}

#[test]
fn days_above_returns_the_indexes() {
    let cases: [(&[i32], i32, &[usize]); 11] = [
        (&[4, 9, 7, 12], 8, &[1, 3]), (&[4, 9, 7, 12], 3, &[0, 1, 2, 3]), (&[4, 9, 7, 12], 12, &[]), (&[4, 9, 7, 12], 11, &[3]),
        (&[9, 4, 4], 8, &[0]), (&[9, 9, 4, 9], 8, &[0, 1, 3]), (&[8, 8], 8, &[]), (&[-5, -1, -9], -6, &[0, 1]), (&[0, 1], 0, &[1]),
        (&[1000, -1000], 999, &[0]), (&[3], 2, &[0]),
    ];
    for (levels, limit, expected) in cases {
        let days: Vec<usize> = days_above(levels, limit);
        assert_eq!(days, expected, "days_above of {levels:?}, with the limit {limit}");
    }
}

#[test]
fn days_above_without_levels() {
    assert!(days_above(&[], 0).is_empty(), "days_above of an empty list should be empty");
}

#[test]
fn days_above_works_for_long_lists() {
    let mut levels = vec![1; 1000];
    let high = [0, 99, 255, 256, 500, 999];
    for day in high {
        levels[day] = 6;
    }
    assert_eq!(days_above(&levels, 5), high, "days_above of 1000 levels, with six of them above the limit");
}

#[test]
fn number_tickets_counts_from_1() {
    let mut list = tickets(&["Ada", "Bo", "Cy"]);
    let () = number_tickets(&mut list);
    for i in 0..3 {
        assert_eq!(list[i].number, i as u32 + 1, "the number of the ticket at index {i}");
        assert_eq!(list[i].name, ["Ada", "Bo", "Cy"][i], "the name on the ticket at index {i}");
    }
}

#[test]
fn number_tickets_replaces_old_numbers() {
    let mut list = tickets(&["Ada", "Ada", "Bo", ""]);
    for ticket in &mut list {
        ticket.number = 40;
    }
    for _ in 0..2 {
        number_tickets(&mut list);
        for i in 0..4 {
            assert_eq!(list[i].number, i as u32 + 1, "the number of the ticket at index {i}, which was a different one before");
        }
    }
    number_tickets(&mut list[2..]);
    for (i, expected) in [1, 2, 1, 2].into_iter().enumerate() {
        assert_eq!(list[i].number, expected, "the number of the ticket at index {i}, after only the last two of four got new numbers");
    }
}

#[test]
fn number_tickets_works_for_every_length() {
    number_tickets(&mut []);
    let mut list = tickets(&vec!["Ada"; 1000]);
    number_tickets(&mut list);
    for i in 0..1000 {
        assert_eq!(list[i].number, i as u32 + 1, "the number of the ticket at index {i}, in a list of 1000");
    }
}

#[test]
fn into_names_returns_all_names_in_order() {
    for names in [&["Ada", "Bo", "Cy"][..], &["Zoë", "", "Ada", "Ada", " edges "], &["Bo"], &[]] {
        let result: Vec<String> = into_names(tickets(names));
        assert_eq!(result, names, "into_names of tickets for {names:?}");
    }
    let many: Vec<String> = (0..1000).map(|n| format!("Guest {n}")).collect();
    let list = many.iter().map(|name| Ticket { name: name.clone(), number: 7 }).collect();
    assert!(into_names(list) == many, "into_names of 1000 tickets should return all 1000 names in order.");
}

#[test]
fn into_names_moves_the_names() {
    let list = tickets(&["Ada Lovelace", "Bo", "Cy"]);
    let (first, last) = (track::follow(&list[0].name), track::follow(&list[2].name));
    let names = into_names(list);
    assert_eq!(names, ["Ada Lovelace", "Bo", "Cy"], "into_names of three tickets");
    assert!(first.is(&names[0]) && last.is(&names[2]), "The names were cloned. Move the original strings into the new Vec.");
}
