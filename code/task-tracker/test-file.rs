use std::fs;
use task_tracker::storage::{load, save, StorageError};
use task_tracker::tasks::{TaskError, TaskList};

/// The path of a file in a new folder for one test.
fn path(name: &str) -> String {
    let folder = std::env::temp_dir().join("task-tracker");
    fs::create_dir_all(&folder).unwrap();
    folder.join(name).to_str().unwrap().to_string()
}

fn text(path: &str) -> String {
    match load(path) {
        Ok(list) => list.to_text(),
        Err(error) => panic!("load returned the error {:?}", error.to_string()),
    }
}

fn list() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn save_writes_the_text_format() {
    let path = path("new.txt");
    assert!(save(&path, &list()).is_ok(), "save should create the file");
    assert_eq!(fs::read_to_string(&path).unwrap(), "[ ] buy rope\n[x] call Ada\n", "the content of the file");
}

#[test]
fn save_replaces_the_old_content() {
    let path = path("old.txt");
    fs::write(&path, "[ ] something\n".repeat(20)).unwrap();
    assert!(save(&path, &list()).is_ok());
    assert_eq!(fs::read_to_string(&path).unwrap(), "[ ] buy rope\n[x] call Ada\n", "the content of the file");
    assert!(save(&path, &TaskList::new()).is_ok());
    assert_eq!(fs::read_to_string(&path).unwrap(), "", "the content of the file for an empty list");
}

#[test]
fn save_returns_errors() {
    assert!(save(&path("no-such-folder/tasks.txt"), &list()).is_err(), "save in a folder that doesn't exist");
}

#[test]
fn load_reads_a_saved_list() {
    let path = path("saved.txt");
    fs::write(&path, "[x] a\n[ ] b\n[ ] a\n").unwrap();
    assert_eq!(text(&path), "[x] a\n[ ] b\n[ ] a\n", "the loaded list");
    assert_eq!(fs::read_to_string(&path).unwrap(), "[x] a\n[ ] b\n[ ] a\n", "load should not change the file");
    fs::write(&path, "").unwrap();
    assert_eq!(text(&path), "", "the list from an empty file");
}

#[test]
fn load_without_a_file_returns_an_empty_list() {
    assert_eq!(text(&path("missing.txt")), "", "the list without a file");
}

#[test]
fn load_reports_a_wrong_line() {
    let path = path("wrong.txt");
    fs::write(&path, "[x] a\nrope\n").unwrap();
    match load(&path) {
        Err(StorageError::Task(error)) => assert_eq!(error, TaskError::WrongLine(2)),
        Err(StorageError::Io(error)) => panic!("expected StorageError::Task, but got StorageError::Io with {error}"),
        Ok(list) => panic!("expected an error, but got a list: {:?}", list.to_text()),
    }
}

#[test]
fn load_reports_a_file_that_cannot_be_read() {
    let binary = path("binary.txt");
    fs::write(&binary, [0x5b, 0x20, 0x5d, 0x20, 0xff, 0xfe]).unwrap();
    let folder = path("folder.txt");
    fs::create_dir_all(&folder).unwrap();
    for (what, path) in [("a file that isn't text", binary), ("a folder", folder)] {
        assert!(matches!(load(&path), Err(StorageError::Io(_))), "load should return StorageError::Io for {what}");
    }
}

#[test]
fn both_errors_can_be_converted() {
    let error = StorageError::from(TaskError::NoSuchTask(7));
    assert_eq!(error.to_string(), "there is no task 7", "the message for StorageError::Task");
    let error = StorageError::from(std::io::Error::other("the disk is full"));
    assert_eq!(error.to_string(), "the disk is full", "the message for StorageError::Io");
}
