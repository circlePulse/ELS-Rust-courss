use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// A new folder, in which the program runs.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("tracker-{name}"));
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    fn with(name: &str, text: &str) -> Folder {
        let folder = Folder::new(name);
        fs::write(folder.0.join("tasks.txt"), text).unwrap();
        folder
    }

    fn file(&self) -> String {
        fs::read_to_string(self.0.join("tasks.txt")).unwrap_or(String::from("(there is no file tasks.txt)"))
    }

    /// Returns the standard output, the standard error and the exit code.
    fn run(&self, args: &[&str]) -> (String, String, Option<i32>) {
        let output = Command::new(env!("CARGO_BIN_EXE_task_tracker")).args(args).current_dir(&self.0).output().unwrap();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim_end_matches('\n').to_string();
        (text(&output.stdout), text(&output.stderr), output.status.code())
    }

    fn succeeds(&self, args: &[&str], expected: &str) {
        let (out, err, code) = self.run(args);
        assert_eq!((out.as_str(), err.as_str(), code), (expected, "", Some(0)), "the output, the messages and the exit code for {args:?}");
    }

    /// Returns the message.
    fn fails(&self, args: &[&str]) -> String {
        let before = self.file();
        let (out, err, code) = self.run(args);
        assert_eq!(code, Some(1), "the exit code for {args:?}, with the message {err:?}");
        assert_eq!(out, "", "the standard output for {args:?} should be empty");
        assert!(!err.trim().is_empty(), "there should be a message on the standard error for {args:?}");
        assert_eq!(self.file(), before, "the file should stay the same after {args:?}");
        err
    }
}

#[test]
fn add_saves_a_task() {
    let folder = Folder::new("add");
    folder.succeeds(&["add", "buy rope"], "");
    assert_eq!(folder.file(), "[ ] buy rope\n", "the file after the first task");
    folder.succeeds(&["add", " call Ada "], "");
    folder.succeeds(&["add", "list"], "");
    assert_eq!(folder.file(), "[ ] buy rope\n[ ] call Ada\n[ ] list\n", "the file after three tasks");
}

#[test]
fn list_prints_all_tasks() {
    let folder = Folder::with("list", "[ ] buy rope\n[x] call Ada\n");
    folder.succeeds(&["list"], "1 [ ] buy rope\n2 [x] call Ada");
    assert_eq!(folder.file(), "[ ] buy rope\n[x] call Ada\n", "the file after list");
    Folder::new("list-without-a-file").succeeds(&["list"], "");
    Folder::with("list-empty", "").succeeds(&["list"], "");
}

#[test]
fn done_marks_a_task() {
    let folder = Folder::with("done", "[ ] a\n[ ] b\n[ ] c\n");
    folder.succeeds(&["done", "2"], "");
    assert_eq!(folder.file(), "[ ] a\n[x] b\n[ ] c\n", "the file after done 2");
    folder.succeeds(&["done", "3"], "");
    folder.succeeds(&["list"], "1 [ ] a\n2 [x] b\n3 [x] c");
}

#[test]
fn mistakes_have_the_message_of_the_library() {
    let folder = Folder::with("mistakes", "[ ] a\n[x] b\n");
    for (args, message) in [
        (["done", "7"], "there is no task 7"), (["done", "0"], "there is no task 0"), (["done", "2"], "task 2 is already done"),
        (["add", ""], "a task needs a text"), (["add", "   "], "a task needs a text"), (["add", "a\nb"], "a task must fit on one line"),
    ] {
        assert_eq!(folder.fails(&args), message, "the message for {args:?}");
    }
    assert_eq!(Folder::new("nothing-yet").fails(&["done", "1"]), "there is no task 1", "the message for done 1 without a file");
}

#[test]
fn wrong_arguments_have_a_message() {
    let folder = Folder::with("arguments", "[ ] a\n[ ] b\n");
    for args in [&[][..], &["jump"], &["jump", "1"], &["add"], &["add", "buy", "rope"], &["list", "all"], &["done"], &["done", "two"], &["done", "-1"], &["done", "1", "2"], &["done", ""], &["List"]] {
        folder.fails(args);
    }
}

#[test]
fn a_damaged_file_stays_as_it_is() {
    for args in [&["list"][..], &["add", "c"], &["done", "1"]] {
        let folder = Folder::with("damaged", "[ ] a\nrope\n");
        assert_eq!(folder.fails(args), "line 2 is not a task", "the message for {args:?}");
    }
}

#[test]
fn a_file_that_cannot_be_read_is_an_error() {
    let folder = Folder::new("folder");
    let path = folder.0.join("tasks.txt");
    fs::create_dir_all(&path).unwrap();
    let reason = fs::read_to_string(&path).unwrap_err().to_string();
    for args in [&["list"][..], &["add", "c"]] {
        let message = folder.fails(args);
        assert!(message.contains("tasks.txt"), "the message for {args:?} should name the file tasks.txt, but it is {message:?}");
        assert!(message.contains(&reason), "the message for {args:?} should also contain the message of the io::Error, {reason:?}, but it is {message:?}");
    }
}
