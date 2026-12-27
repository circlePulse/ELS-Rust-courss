use task_tracker::tasks::{TaskError, TaskList};

/// A list with these tasks. None of them is done.
fn list(texts: &[&str]) -> TaskList {
    let mut list = TaskList::new();
    for text in texts {
        assert_eq!(list.add(text), Ok(()), "add({text:?})");
    }
    list
}

#[test]
fn a_new_list_is_empty() {
    assert_eq!(TaskList::new().lines(), Vec::<String>::new(), "lines() of a new list");
}

#[test]
fn add_appends_a_task() {
    let mut list = list(&["buy rope", "call Ada"]);
    assert_eq!(list.lines(), ["1 [ ] buy rope", "2 [ ] call Ada"], "lines() after two calls of add");
    list.add("buy rope").unwrap();
    assert_eq!(list.lines(), ["1 [ ] buy rope", "2 [ ] call Ada", "3 [ ] buy rope"], "lines() with the same text twice");
    for n in 4..=12 {
        list.add(&format!("task {n}")).unwrap();
    }
    assert_eq!(list.lines()[11], "12 [ ] task 12", "the last line of 12");
}

#[test]
fn add_trims_the_text() {
    let list = list(&["  buy rope ", "\tcall  Ada\n", "[x] é {x}"]);
    assert_eq!(list.lines(), ["1 [ ] buy rope", "2 [ ] call  Ada", "3 [ ] [x] é {x}"], "lines()");
}

#[test]
fn add_needs_a_text() {
    let mut list = list(&["buy rope"]);
    for text in ["", " ", "    ", "\n", " \n \n"] {
        assert_eq!(list.add(text), Err(TaskError::NoText), "add({text:?})");
    }
    assert_eq!(list.lines(), ["1 [ ] buy rope"], "lines() after adding nothing");
}

#[test]
fn add_refuses_several_lines() {
    let mut list = list(&["buy rope"]);
    for text in ["buy\nrope", "a\n\nb", " a\n b ", "a\n[ ] b"] {
        assert_eq!(list.add(text), Err(TaskError::SeveralLines), "add({text:?})");
    }
    assert_eq!(list.lines(), ["1 [ ] buy rope"], "lines() after a text with several lines");
}

#[test]
fn complete_marks_the_task_with_this_number() {
    let mut list = list(&["a", "b", "c", "d"]);
    assert_eq!(list.complete(2), Ok(()), "complete(2)");
    assert_eq!(list.lines(), ["1 [ ] a", "2 [x] b", "3 [ ] c", "4 [ ] d"], "lines() after complete(2)");
    assert_eq!(list.complete(4), Ok(()), "complete(4)");
    assert_eq!(list.complete(1), Ok(()), "complete(1)");
    assert_eq!(list.lines(), ["1 [x] a", "2 [x] b", "3 [ ] c", "4 [x] d"], "lines() after complete(2), complete(4) and complete(1)");
    list.add("e").unwrap();
    assert_eq!(list.lines()[4], "5 [ ] e", "the new task after the others were completed");
}

#[test]
fn complete_needs_an_existing_number() {
    let mut list = list(&["a", "b"]);
    for number in [0, 3, 4, 100, usize::MAX] {
        assert_eq!(list.complete(number), Err(TaskError::NoSuchTask(number)), "complete({number}) in a list with 2 tasks");
    }
    assert_eq!(list.lines(), ["1 [ ] a", "2 [ ] b"], "lines() after wrong numbers");
    assert_eq!(TaskList::new().complete(1), Err(TaskError::NoSuchTask(1)), "complete(1) in an empty list");
}

#[test]
fn complete_works_only_once() {
    let mut list = list(&["a", "a", "b"]);
    list.complete(2).unwrap();
    assert_eq!(list.complete(2), Err(TaskError::AlreadyDone(2)), "complete(2) for the second time");
    assert_eq!(list.complete(2), Err(TaskError::AlreadyDone(2)), "complete(2) for the third time");
    assert_eq!(list.lines(), ["1 [ ] a", "2 [x] a", "3 [ ] b"], "lines()");
    assert_eq!(list.complete(1), Ok(()), "complete(1), with the same text");
}

#[test]
fn errors_have_messages() {
    for (error, message) in [
        (TaskError::NoText, "a task needs a text"), (TaskError::SeveralLines, "a task must fit on one line"),
        (TaskError::NoSuchTask(7), "there is no task 7"), (TaskError::NoSuchTask(0), "there is no task 0"), (TaskError::AlreadyDone(2), "task 2 is already done"),
    ] {
        assert_eq!(error.to_string(), message, "the message of {error:?}");
    }
}

/// Reads your code, because a test can't see in any other way whether a field is private.
#[test]
fn other_code_cannot_change_the_fields() {
    let path = ["src/tasks.rs", "src/tasks/mod.rs", "src/lib.rs"].into_iter().find(|path| std::path::Path::new(path).exists()).unwrap();
    let words = words(path);
    let start = words.windows(2).position(|w| w[0] == "struct" && w[1] == "TaskList").unwrap_or_else(|| panic!("there is no struct TaskList in {path}"));
    let fields = words[start..].iter().skip_while(|w| *w != "{" && *w != "(").take_while(|w| *w != "}" && *w != ";");
    assert_eq!(fields.filter(|w| *w == "pub").count(), 0, "`pub` in front of the fields of TaskList. Other code could then change the list without `add` and `complete`");
}

/// The words and signs of a source file, without its comments and strings.
fn words(path: &str) -> Vec<String> {
    let source = std::fs::read_to_string(path).unwrap_or_else(|_| panic!("there is no file {path}"));
    let (mut words, mut word, mut rest) = (Vec::new(), String::new(), source.as_str());
    while let Some(c) = rest.chars().next() {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        }
        if !word.is_empty() {
            words.push(std::mem::take(&mut word));
        }
        let skip = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            rest.find("*/").map_or(rest.len(), |end| end + 2)
        } else if c == '"' {
            let mut escaped = false;
            let end = rest[1..].find(|c| { let ends = c == '"' && !escaped; escaped = c == '\\' && !escaped; ends });
            end.map_or(rest.len(), |end| end + 2)
        } else if rest.starts_with("'\\") {
            rest[2..].char_indices().skip(1).find(|(_, c)| *c == '\'').map_or(rest.len(), |(end, _)| end + 3)
        } else if c == '\'' && rest.chars().nth(2) == Some('\'') {
            rest.chars().take(3).map(|c| c.len_utf8()).sum()
        } else {
            if !c.is_whitespace() {
                words.push(c.to_string());
            }
            c.len_utf8()
        };
        rest = &rest[skip..];
    }
    words
}
