// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a match guard
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use std::{fmt, fs, io, io::ErrorKind};
use crate::tasks::*;

#[derive(Debug)]
pub enum StorageError { Io(io::Error), Task(TaskError) }
impl From<io::Error> for StorageError { fn from(e: io::Error) -> StorageError { Self::Io(e) } }
impl From<TaskError> for StorageError { fn from(e: TaskError) -> StorageError { Self::Task(e) } }
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Io(e) => e.fmt(f), Self::Task(e) => e.fmt(f) }
    }
}
pub fn load(path: &str) -> Result<TaskList, StorageError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(TaskList::from_text(&text)?),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(TaskList::new()),
        Err(e) => Err(e.into()),
    }
}
pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === accept: an empty text for a missing file
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use std::{fmt, fs, io, io::ErrorKind};
use crate::tasks::*;

#[derive(Debug)]
pub enum StorageError { Io(io::Error), Task(TaskError) }
impl From<io::Error> for StorageError { fn from(e: io::Error) -> StorageError { Self::Io(e) } }
impl From<TaskError> for StorageError { fn from(e: TaskError) -> StorageError { Self::Task(e) } }
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Io(e) => e.fmt(f), Self::Task(e) => e.fmt(f) }
    }
}
pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        other => other?,
    };
    TaskList::from_text(&text).map_err(StorageError::Task)
}
pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === accept: asks whether the file exists
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use std::{fmt, fs, io, io::ErrorKind};
use crate::tasks::*;

#[derive(Debug)]
pub enum StorageError { Io(io::Error), Task(TaskError) }
impl From<io::Error> for StorageError { fn from(e: io::Error) -> StorageError { Self::Io(e) } }
impl From<TaskError> for StorageError { fn from(e: TaskError) -> StorageError { Self::Task(e) } }
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Io(e) => e.fmt(f), Self::Task(e) => e.fmt(f) }
    }
}
pub fn load(path: &str) -> Result<TaskList, StorageError> {
    if !std::path::Path::new(path).exists() { return Ok(TaskList::new()); }
    let text = fs::read_to_string(path)?;
    let list = TaskList::from_text(&text)?;
    Ok(list)
}
pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === accept: fs::exists
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use std::{fmt, fs, io, io::ErrorKind};
use crate::tasks::*;

#[derive(Debug)]
pub enum StorageError { Io(io::Error), Task(TaskError) }
impl From<io::Error> for StorageError { fn from(e: io::Error) -> StorageError { Self::Io(e) } }
impl From<TaskError> for StorageError { fn from(e: TaskError) -> StorageError { Self::Task(e) } }
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Io(e) => e.fmt(f), Self::Task(e) => e.fmt(f) }
    }
}
pub fn load(path: &str) -> Result<TaskList, StorageError> {
    if fs::exists(path)? { Ok(TaskList::from_text(&fs::read_to_string(path)?)?) } else { Ok(TaskList::new()) }
}
pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === accept: reads bytes
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use std::{fmt, fs, io, io::ErrorKind};
use crate::tasks::*;

#[derive(Debug)]
pub enum StorageError { Io(io::Error), Task(TaskError) }
impl From<io::Error> for StorageError { fn from(e: io::Error) -> StorageError { Self::Io(e) } }
impl From<TaskError> for StorageError { fn from(e: TaskError) -> StorageError { Self::Task(e) } }
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Io(e) => e.fmt(f), Self::Task(e) => e.fmt(f) }
    }
}
pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let file = fs::File::open(path);
    if let Err(e) = &file { if e.kind() == ErrorKind::NotFound { return Ok(TaskList::new()); } }
    let mut text = String::new();
    io::Read::read_to_string(&mut file?, &mut text)?;
    Ok(TaskList::from_text(&text)?)
}
pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === accept: File::create
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use std::{fmt, fs, io, io::ErrorKind};
use crate::tasks::*;

#[derive(Debug)]
pub enum StorageError { Io(io::Error), Task(TaskError) }
impl From<io::Error> for StorageError { fn from(e: io::Error) -> StorageError { Self::Io(e) } }
impl From<TaskError> for StorageError { fn from(e: TaskError) -> StorageError { Self::Task(e) } }
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Io(e) => e.fmt(f), Self::Task(e) => e.fmt(f) }
    }
}
pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}


pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    use std::io::Write;
    let mut file = fs::File::create(path)?;
    file.write_all(list.to_text().as_bytes())
}

// === accept: save with a question mark
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    let text = list.to_text();
    fs::write(path, text)?;
    Ok(())
}

// === accept: save returns a StorageError
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> Result<(), StorageError> {
    fs::write(path, list.to_text())?;
    Ok(())
}

// === accept: a match for the format
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    match TaskList::from_text(&text) {
        Ok(list) => Ok(list),
        Err(error) => Err(StorageError::Task(error)),
    }
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === accept: writes to another file first
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use std::{fmt, fs, io, io::ErrorKind};
use crate::tasks::*;

#[derive(Debug)]
pub enum StorageError { Io(io::Error), Task(TaskError) }
impl From<io::Error> for StorageError { fn from(e: io::Error) -> StorageError { Self::Io(e) } }
impl From<TaskError> for StorageError { fn from(e: TaskError) -> StorageError { Self::Task(e) } }
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Io(e) => e.fmt(f), Self::Task(e) => e.fmt(f) }
    }
}
pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}


pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    let new = format!("{path}.new");
    fs::write(&new, list.to_text())?;
    fs::rename(new, path)
}

// === reject: every error is an empty list
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            let _ = error;
            return Ok(TaskList::new());
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === reject: a missing file is an error
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === reject: a wrong line gives an empty list
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    Ok(TaskList::from_text(&text).unwrap_or(TaskList::new()))
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === reject: save appends
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use std::{fmt, fs, io, io::ErrorKind};
use crate::tasks::*;

#[derive(Debug)]
pub enum StorageError { Io(io::Error), Task(TaskError) }
impl From<io::Error> for StorageError { fn from(e: io::Error) -> StorageError { Self::Io(e) } }
impl From<TaskError> for StorageError { fn from(e: TaskError) -> StorageError { Self::Task(e) } }
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Io(e) => e.fmt(f), Self::Task(e) => e.fmt(f) }
    }
}
pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}


pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    let old = fs::read_to_string(path).unwrap_or_default();
    fs::write(path, old + &list.to_text())
}

// === reject: save ignores errors
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    let _ = fs::write(path, list.to_text());
    Ok(())
}

// === reject: save panics
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text()).unwrap();
    Ok(())
}

// === reject: save writes the numbers too
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.lines().join("\n"))
}

// === reject: the errors are mixed up
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(_) => write!(f, "the file can't be read"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === reject: a prefix for the message
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "error: {error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === reject: only one From
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = match TaskList::from_text(&text) {
        Ok(list) => list,
        Err(error) => return Err(StorageError::Task(error)),
    };
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === reject: load deletes the file
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    fs::remove_file(path)?;
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

// === reject: adds a newline
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text() + "\n")
}

// === reject: a file that isn't text is empty
pub mod storage;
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
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
// --- file: src/storage.rs
use std::{fmt, fs, io, io::ErrorKind};
use crate::tasks::*;

#[derive(Debug)]
pub enum StorageError { Io(io::Error), Task(TaskError) }
impl From<io::Error> for StorageError { fn from(e: io::Error) -> StorageError { Self::Io(e) } }
impl From<TaskError> for StorageError { fn from(e: TaskError) -> StorageError { Self::Task(e) } }
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Io(e) => e.fmt(f), Self::Task(e) => e.fmt(f) }
    }
}
pub fn load(path: &str) -> Result<TaskList, StorageError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(TaskList::from_text(&text)?),
        Err(e) if e.kind() == ErrorKind::NotFound || e.kind() == ErrorKind::InvalidData => Ok(TaskList::new()),
        Err(e) => Err(e.into()),
    }
}
pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}

