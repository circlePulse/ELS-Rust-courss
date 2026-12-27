use task_tracker::tasks::{TaskError, TaskList};

fn lines(text: &str) -> Vec<String> {
    match TaskList::from_text(text) {
        Ok(list) => list.lines(),
        Err(error) => panic!("from_text({text:?}) returned the error {:?}", error.to_string()),
    }
}

#[test]
fn to_text_has_one_line_for_each_task() {
    let mut list = TaskList::new();
    assert_eq!(list.to_text(), "", "to_text() of an empty list");
    list.add("buy rope").unwrap();
    assert_eq!(list.to_text(), "[ ] buy rope\n", "to_text() with one task");
    list.add(" call Ada ").unwrap();
    list.add("buy rope").unwrap();
    list.complete(2).unwrap();
    assert_eq!(list.to_text(), "[ ] buy rope\n[x] call Ada\n[ ] buy rope\n", "to_text() with three tasks");
}

#[test]
fn from_text_reads_every_line() {
    assert_eq!(lines(""), Vec::<String>::new(), "the lines for an empty text");
    assert_eq!(lines("[ ] buy rope\n"), ["1 [ ] buy rope"]);
    assert_eq!(lines("[x] a\n[ ] b\n[x] c\n[ ] a\n"), ["1 [x] a", "2 [ ] b", "3 [x] c", "4 [ ] a"]);
    assert_eq!(lines("[x] a\n[ ] b"), ["1 [x] a", "2 [ ] b"], "the last line without a newline");
}

#[test]
fn from_text_returns_a_list_that_works() {
    let mut list = TaskList::from_text("[ ] a\n[x] b\n").unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(list.complete(2), Err(TaskError::AlreadyDone(2)), "complete(2)");
    assert_eq!(list.complete(1), Ok(()), "complete(1)");
    assert_eq!(list.add("c"), Ok(()), "add(\"c\")");
    assert_eq!(list.to_text(), "[x] a\n[x] b\n[ ] c\n", "to_text()");
}

#[test]
fn unusual_texts_survive() {
    let mut list = TaskList::new();
    let texts = ["[x] odd", "[ ] odd", "x", "[ ]", "a  b", "é", "1 [ ] a", "{x}", "# list", "a,b;c\td"];
    for text in texts {
        list.add(text).unwrap();
    }
    list.complete(1).unwrap();
    list.complete(4).unwrap();
    let text = list.to_text();
    assert_eq!(lines(&text), list.lines(), "the lines after to_text and from_text, for the text {text:?}");
    assert_eq!(list.lines()[0], "1 [x] [x] odd");
}

#[test]
fn from_text_names_the_first_wrong_line() {
    for (text, number) in [
        ("rope\n", 1), ("[ ] a\nrope\n", 2), ("[ ] a\n[x] b\n[y] c\n[ ] d\nrope\n", 3), ("[ ] a\n[X] b", 2), ("[]a", 1), ("[ ]a\n", 1), ("[x]a\n", 1), ("[x] a\n x] b\n", 2),
        ("[ ] a\n1 [ ] b\n", 2), ("[ ] a\n- [ ] b\n", 2), ("[é] a", 1), ("[", 1), ("[ ]é", 1), ("[x]é a", 1), ("éé", 1), (" [ ] a", 1), ("[ ] a\n\t[x] b\n", 2),
    ] {
        assert_eq!(TaskList::from_text(text).err(), Some(TaskError::WrongLine(number)), "the error of from_text({text:?})");
    }
}

#[test]
fn from_text_needs_a_text_in_every_line() {
    for (text, number) in [("[ ] a\n[ ] \n", 2), ("[ ] a\n[ ] b\n[x]   \n", 3), ("[ ] a\n\n[ ] b\n", 2), ("\n", 1), ("[ ] a\n   \n[ ] b\n", 2), ("[ ] a\n[x] b\n\n", 3), ("[ ]\n", 1)] {
        assert_eq!(TaskList::from_text(text).err(), Some(TaskError::WrongLine(number)), "the error of from_text({text:?})");
    }
}

#[test]
fn a_wrong_line_has_a_message() {
    assert_eq!(TaskError::WrongLine(3).to_string(), "line 3 is not a task");
}
