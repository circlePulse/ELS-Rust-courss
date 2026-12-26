use exercise::{Job, finish_order};
use std::collections::VecDeque;

fn check(jobs: &[(&str, u32)], per_turn: u32, expected: &[&str]) {
    let queue: VecDeque<Job> = jobs.iter().map(|(name, pages)| Job { name: name.to_string(), pages: *pages }).collect();
    let finished: Vec<String> = finish_order(queue, per_turn);
    assert_eq!(finished, expected, "finish_order of {jobs:?} with {per_turn} pages per turn");
}

#[test]
fn finish_order_sends_long_jobs_to_the_back() {
    check(&[("map", 5), ("poem", 1), ("book", 9)], 4, &["poem", "map", "book"]);
    check(&[("book", 9), ("map", 5), ("poem", 1)], 4, &["poem", "map", "book"]);
    check(&[("a", 3), ("b", 2), ("c", 1)], 1, &["c", "b", "a"]);
    check(&[("a", 2), ("b", 3), ("c", 1), ("d", 2)], 1, &["c", "a", "d", "b"]);
    check(&[("a", 30), ("b", 10), ("c", 20)], 10, &["b", "c", "a"]);
}

#[test]
fn finish_order_when_the_pages_fit_exactly() {
    check(&[("map", 4), ("poem", 1)], 4, &["map", "poem"]);
    check(&[("map", 8), ("poem", 4), ("list", 5)], 4, &["poem", "map", "list"]);
    check(&[("a", 1), ("b", 1), ("c", 1)], 1, &["a", "b", "c"]);
}

#[test]
fn finish_order_when_every_job_is_short() {
    check(&[("map", 3), ("poem", 1), ("book", 9)], 10, &["map", "poem", "book"]);
    check(&[("map", 3), ("poem", 1), ("book", 9)], 1000, &["map", "poem", "book"]);
}

#[test]
fn finish_order_with_one_job_or_none() {
    check(&[], 4, &[]);
    check(&[("map", 1)], 4, &["map"]);
    check(&[("map", 100)], 4, &["map"]);
}

#[test]
fn finish_order_with_repeated_names() {
    check(&[("map", 5), ("map", 1), ("poem", 2), ("map", 9)], 4, &["map", "poem", "map", "map"]);
    check(&[("", 1), (" ", 1), ("Zoë", 1), ("{name}", 1)], 4, &["", " ", "Zoë", "{name}"]);
}

#[test]
fn finish_order_agrees_with_counting_the_turns() {
    // a job finishes in the round in which its last pages are printed. In one round, the order is the one from the start
    for per_turn in [1u32, 2, 3, 7, 10, 100] {
        for size in [2u32, 5, 20, 60] {
            let jobs: Vec<(String, u32)> = (0..size).map(|n| (format!("job {n}"), (n * 37 + 11) % 50 + 1)).collect();
            let mut expected: Vec<(u32, u32)> = (0..size).map(|n| (jobs[n as usize].1.div_ceil(per_turn), n)).collect();
            expected.sort();
            let queue: VecDeque<Job> = jobs.iter().map(|(name, pages)| Job { name: name.clone(), pages: *pages }).collect();
            let names: Vec<String> = expected.iter().map(|(_, n)| format!("job {n}")).collect();
            assert_eq!(finish_order(queue, per_turn), names, "finish_order of {jobs:?} with {per_turn} pages per turn");
        }
    }
}

#[test]
fn finish_order_with_large_numbers() {
    check(&[("book", 1000), ("map", 999), ("poem", 1)], 1, &["poem", "map", "book"]);
}
