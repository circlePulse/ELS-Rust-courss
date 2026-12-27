// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a set for the tasks that are done
pub mod tasks;
// --- file: src/tasks.rs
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

// === accept: an enum for the state
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
enum State {
    Open,
    Done,
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    state: State,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.state == State::Done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            state: State::Open,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.state == State::Done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.state = State::Done;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}

// === accept: cuts off four bytes
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let (done, text) = match line.get(..4) {
                Some("[ ] ") => (false, &line[4..]),
                Some("[x] ") => (true, &line[4..]),
                _ => return Err(TaskError::WrongLine(number)),
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}

// === accept: starts_with
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            if !line.starts_with("[ ] ") && !line.starts_with("[x] ") {
                return Err(TaskError::WrongLine(number));
            }
            let done = line.starts_with("[x] ");
            let text = &line[4..];
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}

// === accept: a tuple struct
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList(Vec<Task>);

impl TaskList {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.0.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.0.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.0[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.0.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.0 {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}

// === accept: get_mut
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        let index = number.checked_sub(1).ok_or(TaskError::NoSuchTask(number))?;
        let Some(task) = self.tasks.get_mut(index) else {
            return Err(TaskError::NoSuchTask(number));
        };
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}

// === accept: a Vec of tuples
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}


fn line((done, text): &(bool, String)) -> String {
    if *done { format!("[x] {text}") } else { format!("[ ] {text}") }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<(bool, String)>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push((false, text.to_owned()));
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.0 {
            return Err(TaskError::AlreadyDone(number));
        }
        task.0 = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, line(task)));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&line(task));
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}

// === accept: numbers inside the tasks
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    number: usize,
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            number: self.tasks.len() + 1,
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        for task in &mut self.tasks {
            if task.number == number {
                if task.done {
                    return Err(TaskError::AlreadyDone(number));
                }
                task.done = true;
                return Ok(());
            }
        }
        Err(TaskError::NoSuchTask(number))
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for task in &self.tasks {
            lines.push(format!("{} {}", task.number, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}

// === accept: a private function checks the text
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = check(text)?;
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}

fn check(text: &str) -> Result<&str, TaskError> {
    let text = text.trim();
    if text.is_empty() {
        Err(TaskError::NoText)
    } else if text.find('\n').is_some() {
        Err(TaskError::SeveralLines)
    } else {
        Ok(text)
    }
}

// === accept: the errors in their own module inside the file
pub mod tasks;
// --- file: src/tasks.rs
mod errors {
use std::fmt;
#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}
}
pub use errors::TaskError;

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}

// === accept: only this milestone
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: counts from 0
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index, task.line()));
        }
        lines
    }
}

// === reject: keeps the spaces
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        if text.trim().is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: accepts spaces as a text
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        let text = text.trim();
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: accepts several lines
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains("\n\n") {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: replaces newlines
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        self.tasks.push(Task {
            text: text.replace('\n', " "),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: panics for the number 0
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: one number too many
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() + 1 {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: the last number doesn't exist
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number >= self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: completes it twice
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: the second time opens it again
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            task.done = false;
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: marks the next task
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let last = self.tasks.len() - 1;
        let task = &mut self.tasks[number.min(last)];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: public fields
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    pub tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: another message
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "no such task: {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: the error has the index
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number.wrapping_sub(1)));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: removes completed tasks
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        self.tasks.remove(number - 1);
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: a capital X
pub mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[X]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

// === reject: the module is private
mod tasks;
// --- file: src/tasks.rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}

