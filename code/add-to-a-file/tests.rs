use exercise::{add_line, copy_without_empty_lines};
use std::fs;
use std::io;

/// A folder of its own for each test, because tests run at the same time.
fn folder(name: &str) -> String {
    let _ = fs::remove_dir_all(name);
    fs::create_dir(name).unwrap();
    name.to_string()
}

#[test]
fn add_line_creates_the_file() {
    let path = folder("creates") + "/log.txt";
    let result: io::Result<()> = add_line(&path, "high tide");
    assert!(result.is_ok(), "add_line with a file that doesn't exist yet returned {result:?}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "high tide\n", "the file after one add_line");
}

#[test]
fn add_line_keeps_the_old_lines() {
    let path = folder("keeps") + "/log.txt";
    let mut expected = String::from("first\n\n  third\n");
    fs::write(&path, &expected).unwrap();
    for line in ["high tide", "", "low tide", " Zoë ", "high tide", "{line}"] {
        let result = add_line(&path, line);
        assert!(result.is_ok(), "add_line({line:?}) returned {result:?}");
        expected.push_str(line);
        expected.push('\n');
        assert_eq!(fs::read_to_string(&path).unwrap(), expected, "the file after add_line({line:?})");
    }
}

#[test]
fn add_line_works_with_an_empty_file() {
    let path = folder("empty") + "/log.txt";
    fs::write(&path, "").unwrap();
    let result = add_line(&path, "high tide");
    assert!(result.is_ok(), "add_line with an empty file returned {result:?}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "high tide\n", "the empty file after one add_line");
}

#[test]
fn add_line_returns_other_errors() {
    let place = folder("others");
    let result = add_line(&place, "high tide");
    assert!(result.is_err(), "add_line with a folder as the path should return an error");
    let result = add_line(&(place + "/missing/log.txt"), "high tide");
    assert!(result.is_err(), "add_line with a file in a folder that doesn't exist should return an error");
}

#[test]
fn add_line_never_destroys_a_file() {
    let path = folder("destroys") + "/picture.png";
    let content = [137, 80, 78, 71, 255, 254, 0, 10];
    fs::write(&path, content).unwrap();
    let result = add_line(&path, "high tide");
    let after = fs::read(&path).unwrap();
    assert!(after.starts_with(&content), "The file wasn't valid UTF-8. After add_line, its old content is gone.");
    if after.len() == content.len() {
        assert!(result.is_err(), "The file isn't valid UTF-8, so read_to_string returns an error. add_line added nothing, so it should return this error.");
    }
}

#[test]
fn copy_without_empty_lines_removes_them() {
    let place = folder("copies");
    let (from, to) = (format!("{place}/from.txt"), format!("{place}/to.txt"));
    for (text, expected, removed) in [
        ("a\n\nb\n", "a\nb\n", 1), ("a\nb\n", "a\nb\n", 0), ("\n\n\n", "", 3), ("", "", 0), ("\na\n\n\nb\n\n", "a\nb\n", 4),
        ("a\n \nb\n", "a\n \nb\n", 0), ("  a \n\n\tZoë\n", "  a \n\tZoë\n", 1), ("a\na\n\na\n", "a\na\na\n", 1),
    ] {
        fs::write(&from, text).unwrap();
        fs::write(&to, "something old that is longer than the new text\n").unwrap();
        let result: io::Result<usize> = copy_without_empty_lines(&from, &to);
        match result {
            Ok(number) => assert_eq!(number, removed, "the result of copy_without_empty_lines for {text:?}"),
            Err(error) => panic!("copy_without_empty_lines for {text:?} returned an error: {error}"),
        }
        assert_eq!(fs::read_to_string(&to).unwrap(), expected, "the new file for {text:?}");
        assert_eq!(fs::read_to_string(&from).unwrap(), text, "the original file after copy_without_empty_lines");
    }
}

#[test]
fn copy_without_empty_lines_creates_the_new_file() {
    let place = folder("new");
    let (from, to) = (format!("{place}/from.txt"), format!("{place}/to.txt"));
    fs::write(&from, "\nhigh\n").unwrap();
    let result = copy_without_empty_lines(&from, &to);
    assert!(matches!(result, Ok(1)), "copy_without_empty_lines for \"\\nhigh\\n\" returned {result:?}, but one line was removed");
    assert_eq!(fs::read_to_string(&to).unwrap(), "high\n", "the new file");
}

#[test]
fn copy_without_empty_lines_returns_the_errors() {
    let place = folder("errors");
    let (from, to) = (format!("{place}/from.txt"), format!("{place}/to.txt"));
    let result = copy_without_empty_lines(&from, &to);
    match result {
        Ok(number) => panic!("The first file doesn't exist, but copy_without_empty_lines returned Ok({number})"),
        Err(error) => assert_eq!(error.kind(), io::ErrorKind::NotFound, "the kind of the error if the first file doesn't exist"),
    }
    assert!(!fs::exists(&to).unwrap(), "The first file doesn't exist, so the second one must not be created.");
    fs::write(&from, "high\n").unwrap();
    assert!(copy_without_empty_lines(&from, &place).is_err(), "copy_without_empty_lines with a folder as the second path should return an error");
}
