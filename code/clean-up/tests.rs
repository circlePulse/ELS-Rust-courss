use exercise::{longest, report, walking_time};

#[test]
fn longest_returns_the_largest_length() {
    for (lengths, expected) in [(vec![5], 5), (vec![5, 9, 7], 9), (vec![9, 5, 7], 9), (vec![5, 7, 9], 9), (vec![4, 4], 4), (vec![0, 0, 1], 1), (vec![0], 0), (vec![1, u32::MAX, 3], u32::MAX)] {
        assert_eq!(longest(&lengths), expected, "longest(&{lengths:?})");
    }
}

#[test]
#[should_panic]
fn longest_still_panics_for_an_empty_slice() {
    longest(&[]);
}

#[test]
fn report_still_has_one_line_for_each_hike() {
    let names = |list: &[&str]| -> Vec<String> { list.iter().map(|name| name.to_string()).collect() };
    for (list, lengths, expected) in [
        (vec![], vec![], "no hikes"),
        (vec!["Lake"], vec![4200], "Lake: 4200 m\n"),
        (vec!["Lake", "Old mill", "Lake"], vec![4200, 900, 0], "Lake: 4200 m\nOld mill: 900 m\nLake: 0 m\n"),
        (vec!["", "{x}"], vec![1, 2], ": 1 m\n{x}: 2 m\n"),
    ] {
        assert_eq!(report(&names(&list), &lengths), expected, "report(&{list:?}, &{lengths:?})");
    }
}

#[test]
fn walking_time_still_counts_started_kilometres() {
    for (metres, minutes) in [(0, 0), (1, 15), (999, 15), (1000, 15), (1001, 30), (1200, 30), (2000, 30), (12_500, 195), (100_000, 1500)] {
        assert_eq!(walking_time(metres), minutes, "walking_time({metres})");
    }
}

/// Reads your code, because a test can't see comments in any other way.
#[test]
fn walking_time_has_a_doc_comment_with_an_example() {
    let code = std::fs::read_to_string("src/lib.rs").unwrap();
    let before = code.split("fn walking_time").next().unwrap();
    // the lines above the function, from the bottom up, until something that is no comment
    let mut comment: Vec<&str> = Vec::new();
    let mut block = false;
    for line in before.trim_end_matches("pub ").trim_end().lines().rev() {
        let line = line.trim();
        if line.ends_with("*/") {
            block = true;
        }
        if !(block || line.starts_with("///") || line.starts_with("#[")) {
            break;
        }
        if line.starts_with("/*") {
            block = false;
            if !line.starts_with("/**") {
                comment.clear();
                break;
            }
        }
        comment.insert(0, line);
    }
    assert!(!comment.is_empty(), "there is no doc comment right above `walking_time`");
    let text = comment.join("\n");
    let parts: Vec<&str> = text.split("```").collect();
    assert!(parts.len() >= 3, "the doc comment of `walking_time` has no example between two lines with ```");
    assert!(parts[1].contains("walking_time("), "the example has to call `walking_time`");
    assert!(parts[1].contains("assert"), "the example has to compare the result, for example with assert_eq!");
    let words = parts[0].split_whitespace().filter(|word| word.chars().any(|c| c.is_alphabetic())).count();
    assert!(words >= 3, "the doc comment has to say what the function returns, before the example");
}
