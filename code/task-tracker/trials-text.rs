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

// === reject: no newline at the end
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

// === reject: the numbers are in the text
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
            text.push_str(&format!("1 {}", task.line()));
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

// === reject: forgets what is done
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
        }
        Ok(list)
    }
}

// === reject: counts lines from 0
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
            let number = index;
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
                list.complete(number + 1)?;
            }
        }
        Ok(list)
    }
}

// === reject: skips empty lines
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
            if line.is_empty() {
                continue;
            }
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
                { let last = list.tasks.len(); list.complete(last)?; }
            }
        }
        Ok(list)
    }
}

// === reject: skips wrong lines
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
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                continue;
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                { let last = list.tasks.len(); list.complete(last)?; }
            }
        }
        Ok(list)
    }
}

// === reject: returns the error of add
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
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            list.add(text)?;
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}

// === reject: panics for a wrong line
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
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                panic!("line {number}");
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

// === reject: reads without the space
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
            let done = line.starts_with("[x]");
            let rest = if done {
                line.strip_prefix("[x]")
            } else {
                line.strip_prefix("[ ]")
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

// === reject: searches for the mark anywhere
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
            let done = line.contains("[x]");
            let text = line.replace("[ ] ", "").replace("[x] ", "");
            let text = text.as_str();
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

// === reject: a capital X counts too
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
            let line = &line.replace("[X] ", "[x] ");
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

// === reject: an empty text is an error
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
        if text.is_empty() {
            return Err(TaskError::WrongLine(1));
        }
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

// === reject: the message is missing the number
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
            TaskError::WrongLine(number) => write!(f, "line {number} is wrong"),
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

// === reject: lines and text are the same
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
            text.push_str(&task.text);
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

// === reject: from_text panics if byte 4 is inside a letter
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
            TaskError::NoSuchTask(n) => write!(f, "there is no task {n}"),
            TaskError::AlreadyDone(n) => write!(f, "task {n} is already done"),
            TaskError::WrongLine(n) => write!(f, "line {n} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> TaskList {
        TaskList { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task { text: text.to_string(), done: false });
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
        for (i, task) in self.tasks.iter().enumerate() {
            let mark = if task.done { 'x' } else { ' ' };
            lines.push(format!("{} [{mark}] {}", i + 1, task.text));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(if task.done { "[x] " } else { "[ ] " });
            text.push_str(&task.text);
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<TaskList, TaskError> {
        let mut list = TaskList::new();
        for (i, line) in text.lines().enumerate() {
            let wrong = Err(TaskError::WrongLine(i + 1));
            if line.len() < 4 || (&line[..4] != "[ ] " && &line[..4] != "[x] ") {
                return wrong;
            }
            let (rest, done) = if let Some(rest) = line.strip_prefix("[ ] ") {
                (rest, false)
            } else if let Some(rest) = line.strip_prefix("[x] ") {
                (rest, true)
            } else {
                return wrong;
            };
            if list.add(rest).is_err() {
                return wrong;
            }
            if done {
                list.complete(i + 1)?;
            }
        }
        Ok(list)
    }
}

// === reject: a line with only spaces is skipped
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
            TaskError::NoSuchTask(n) => write!(f, "there is no task {n}"),
            TaskError::AlreadyDone(n) => write!(f, "task {n} is already done"),
            TaskError::WrongLine(n) => write!(f, "line {n} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> TaskList {
        TaskList { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task { text: text.to_string(), done: false });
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
        for (i, task) in self.tasks.iter().enumerate() {
            let mark = if task.done { 'x' } else { ' ' };
            lines.push(format!("{} [{mark}] {}", i + 1, task.text));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(if task.done { "[x] " } else { "[ ] " });
            text.push_str(&task.text);
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<TaskList, TaskError> {
        let mut list = TaskList::new();
        for (i, line) in text.lines().enumerate() {
            if line.trim().is_empty() && !line.is_empty() {
                continue;
            }
            let wrong = Err(TaskError::WrongLine(i + 1));
            let (rest, done) = if let Some(rest) = line.strip_prefix("[ ] ") {
                (rest, false)
            } else if let Some(rest) = line.strip_prefix("[x] ") {
                (rest, true)
            } else {
                return wrong;
            };
            if list.add(rest).is_err() {
                return wrong;
            }
            if done {
                list.complete(i + 1)?;
            }
        }
        Ok(list)
    }
}

// === reject: the lines are trimmed first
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
            TaskError::NoSuchTask(n) => write!(f, "there is no task {n}"),
            TaskError::AlreadyDone(n) => write!(f, "task {n} is already done"),
            TaskError::WrongLine(n) => write!(f, "line {n} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> TaskList {
        TaskList { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task { text: text.to_string(), done: false });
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
        for (i, task) in self.tasks.iter().enumerate() {
            let mark = if task.done { 'x' } else { ' ' };
            lines.push(format!("{} [{mark}] {}", i + 1, task.text));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(if task.done { "[x] " } else { "[ ] " });
            text.push_str(&task.text);
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<TaskList, TaskError> {
        let mut list = TaskList::new();
        for (i, line) in text.lines().enumerate() {
            let wrong = Err(TaskError::WrongLine(i + 1));
            let (rest, done) = if let Some(rest) = line.trim_start().strip_prefix("[ ] ") {
                (rest, false)
            } else if let Some(rest) = line.trim_start().strip_prefix("[x] ") {
                (rest, true)
            } else {
                return wrong;
            };
            if list.add(rest).is_err() {
                return wrong;
            }
            if done {
                list.complete(i + 1)?;
            }
        }
        Ok(list)
    }
}
