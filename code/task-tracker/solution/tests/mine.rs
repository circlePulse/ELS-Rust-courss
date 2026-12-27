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
