// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: one long test
use task_tracker::tasks::TaskList;

#[test]
fn everything() {
    let mut l = TaskList::new();
    assert!(l.add(" ").is_err() && l.add("a\nb").is_err());
    l.add("a").unwrap(); l.add("b").unwrap();
    assert!(l.complete(0).is_err());
    l.complete(2).unwrap();
    assert!(l.complete(2).is_err());
    assert_eq!(l.to_text(), "[ ] a\n[x] b\n");
    assert_eq!(l.lines(), vec!["1 [ ] a".to_string(), "2 [x] b".to_string()]);
    assert!(TaskList::from_text("[ ] a\n\n").is_err());
    match TaskList::from_text("[ ] a\nb") { Err(e) => assert_eq!(e.to_string(), "line 2 is not a task"), Ok(_) => panic!("no error") }
}

// === accept: in a module
#[cfg(test)]
mod tests {
    use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}
}

// === accept: imports everything
use task_tracker::tasks::*;

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === accept: compares lists
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn there_and_back() {
    let list = three_tasks();
    assert!(list.to_text().contains("[x] call Ada"));
    assert_eq!(TaskList::from_text(&list.to_text()), Ok(list));
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === accept: compares the whole result
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn wrong() {
    assert_eq!(TaskList::from_text("rope"), Err(TaskError::WrongLine(1)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === accept: compares messages
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn wrong() {
    let error = TaskList::from_text("[ ] a\n[y] b").unwrap_err();
    assert_eq!(error.to_string(), "line 2 is not a task");
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === accept: tables
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn texts() {
    for (text, expected) in [("", Err(TaskError::NoText)), ("  ", Err(TaskError::NoText)), ("a\nb", Err(TaskError::SeveralLines)), (" a ", Ok(()))] {
        assert_eq!(TaskList::new().add(text), expected, "{text:?}");
    }
}
#[test]
fn numbers() {
    for (number, expected) in [(0, Err(TaskError::NoSuchTask(0))), (1, Ok(())), (2, Err(TaskError::AlreadyDone(2))), (3, Ok(())), (4, Err(TaskError::NoSuchTask(4)))] {
        assert_eq!(three_tasks().complete(number), expected, "{number}");
    }
    let mut list = three_tasks();
    list.complete(3).unwrap();
    assert_eq!(list.to_text(), "[ ] buy rope\n[x] call Ada\n[x] paint the door\n");
}
#[test]
fn lines() {
    for (text, line) in [("rope", 1), ("[ ] a\n\n", 2), ("[ ] a\n[x] b\n[]", 3)] {
        assert_eq!(TaskList::from_text(text).err(), Some(TaskError::WrongLine(line)), "{text:?}");
    }
}

// === accept: matches with a pattern
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn empty_line() {
    assert!(matches!(TaskList::from_text("\n"), Err(TaskError::WrongLine(1))));
}

// === accept: tests that return a Result
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_the_last() -> Result<(), TaskError> {
    let mut list = TaskList::new();
    list.add("a")?;
    list.add("b")?;
    list.complete(2)?;
    assert_eq!(list.lines()[1], "2 [x] b");
    Ok(())
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === accept: a clone of the list
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn twice() {
    let mut list = three_tasks();
    let before = list.lines();
    assert!(list.complete(2).is_err());
    assert_eq!(list.lines(), before);
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === accept: more tests for the messages
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn messages() {
    assert_eq!(format!("{}", TaskError::NoText), "a task needs a text");
    assert_eq!(TaskError::AlreadyDone(3).to_string(), "task 3 is already done");
}

// === reject: no tests
// use task_tracker::tasks::{TaskError, TaskList};

// === reject: only add
use task_tracker::tasks::{TaskError, TaskList};

#[test]
fn add() {
    let mut list = TaskList::new();
    assert_eq!(list.add("a"), Ok(()));
    assert_eq!(list.add(" "), Err(TaskError::NoText));
    assert_eq!(list.add("a\nb"), Err(TaskError::SeveralLines));
}

// === reject: nothing about the text
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

// === reject: compares the function with itself
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn text() {
    assert_eq!(three_tasks().to_text(), three_tasks().to_text());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === reject: expects Ok for the second time
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn twice() {
    assert_eq!(three_tasks().complete(2), Ok(()));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === reject: expects the first line to be 0
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn wrong() {
    assert_eq!(TaskList::from_text("rope").err(), Some(TaskError::WrongLine(0)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === reject: expects a text without a newline at the end
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn text() {
    assert_eq!(three_tasks().to_text(), "[ ] buy rope\n[x] call Ada\n[ ] paint the door");
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === reject: only one round trip
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn text() {
    let mut list = TaskList::new();
    list.add("a").unwrap();
    assert_eq!(TaskList::from_text(&list.to_text()).unwrap().lines(), list.lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === reject: should_panic around everything
use task_tracker::tasks::{TaskError, TaskList};

#[test]
#[should_panic]
fn everything() {
    let mut l = TaskList::new();
    assert!(l.add(" ").is_err() && l.add("a\nb").is_err());
    l.add("a").unwrap(); l.add("b").unwrap();
    assert!(l.complete(0).is_err());
    l.complete(2).unwrap();
    assert!(l.complete(2).is_err());
    assert_eq!(l.to_text(), "[ ] a\n[x] b\n");
    assert_eq!(l.lines(), vec!["1 [ ] a".to_string(), "2 [x] b".to_string()]);
    assert!(TaskList::from_text("[ ] a\n\n").is_err());
    match TaskList::from_text("[ ] a\nb") { Err(e) => assert_eq!(e.to_string(), "line 2 is not a task"), Ok(_) => panic!("no error") }
}

// === reject: empty lines and empty texts are not tried
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

// === reject: wants a certain Debug text
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn debug() {
    assert_eq!(format!("{:?}", three_tasks()), "TaskList { tasks: [] }");
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result.err(), Some(TaskError::WrongLine(2)));
}

