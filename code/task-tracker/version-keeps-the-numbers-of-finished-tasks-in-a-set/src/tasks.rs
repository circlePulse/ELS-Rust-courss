use std::collections::BTreeSet;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum TaskError { NoText, SeveralLines, NoSuchTask(usize), AlreadyDone(usize), WrongLine(usize) }

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::NoText => "a task needs a text".to_string(),
            Self::SeveralLines => "a task must fit on one line".to_string(),
            Self::NoSuchTask(n) => format!("there is no task {n}"),
            Self::AlreadyDone(n) => format!("task {n} is already done"),
            Self::WrongLine(n) => format!("line {n} is not a task"),
        };
        f.write_str(&text)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TaskList { texts: Vec<String>, done: BTreeSet<usize> }

impl TaskList {
    pub fn new() -> TaskList { TaskList::default() }
    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        match text.trim() {
            "" => Err(TaskError::NoText),
            t if t.lines().count() > 1 => Err(TaskError::SeveralLines),
            t => { self.texts.push(t.to_string()); Ok(()) }
        }
    }
    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if !(1..=self.texts.len()).contains(&number) { return Err(TaskError::NoSuchTask(number)); }
        if self.done.insert(number) { Ok(()) } else { Err(TaskError::AlreadyDone(number)) }
    }
    fn line(&self, number: usize) -> String {
        format!("[{}] {}", if self.done.contains(&number) { 'x' } else { ' ' }, self.texts[number - 1])
    }
    pub fn lines(&self) -> Vec<String> { (1..=self.texts.len()).map(|n| format!("{n} {}", self.line(n))).collect() }
    pub fn to_text(&self) -> String { (1..=self.texts.len()).map(|n| self.line(n) + "\n").collect() }
    pub fn from_text(text: &str) -> Result<TaskList, TaskError> {
        let mut list = TaskList::new();
        for (i, line) in text.lines().enumerate() {
            let wrong = Err(TaskError::WrongLine(i + 1));
            let Some((mark, text)) = line.split_once("] ") else { return wrong; };
            if text.trim().is_empty() { return wrong; }
            match mark {
                "[ " => {}
                "[x" => { list.done.insert(i + 1); }
                _ => return wrong,
            }
            list.texts.push(text.to_string());
        }
        Ok(list)
    }
}
