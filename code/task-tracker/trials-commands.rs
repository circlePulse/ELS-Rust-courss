// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: one function and slice patterns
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::{env, process};
use task_tracker::storage::{load, save, StorageError};
fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(|a| a.as_str()).collect();
    let text = |e| match e { StorageError::Io(e) => format!("tasks.txt: {e}"), StorageError::Task(e) => format!("{e}") };
    let mut list = load("tasks.txt").map_err(text)?;
    match args[..] {
        ["list"] => { for line in list.lines() { println!("{line}"); } return Ok(()); }
        ["add", text] => list.add(text).map_err(|e| e.to_string())?,
        ["done", n] => list.complete(n.parse().map_err(|_| "that is no number")?).map_err(|e| e.to_string())?,
        _ => return Err("usage: add TEXT | list | done NUMBER".into()),
    }
    save("tasks.txt", &list).map_err(|e| e.to_string())
}
fn main() { if let Err(e) = run() { eprintln!("{e}"); process::exit(1); } }

// === accept: ExitCode and closures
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::process::ExitCode;
use task_tracker::{storage, storage::StorageError, tasks::TaskList};
fn change(f: impl FnOnce(&mut TaskList) -> Result<(), StorageError>) -> Result<(), StorageError> {
    let mut list = storage::load("tasks.txt")?;
    f(&mut list)?;
    Ok(storage::save("tasks.txt", &list)?)
}
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let args: Vec<&str> = args[1..].iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["add", text] => change(|l| Ok(l.add(text)?)),
        ["list"] => storage::load("tasks.txt").map(|l| l.lines().iter().for_each(|l| println!("{l}"))),
        ["done", n] if n.parse::<usize>().is_ok() => change(|l| Ok(l.complete(n.parse().unwrap())?)),
        _ => { eprintln!("add, list or done"); return ExitCode::from(1); }
    };
    match result { Ok(()) => ExitCode::SUCCESS, Err(StorageError::Io(e)) => { eprintln!("The file tasks.txt: {e}"); ExitCode::FAILURE } Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } }
}

// === accept: everything in main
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 { eprintln!("a command, please"); process::exit(1); }
    let mut list = match storage::load("tasks.txt") {
        Ok(list) => list,
        Err(storage::StorageError::Io(error)) => { eprintln!("can't read tasks.txt ({error})"); process::exit(1); }
        Err(error) => { eprintln!("{error}"); process::exit(1); }
    };
    if args[1] == "list" && args.len() == 2 {
        for line in list.lines() { println!("{line}"); }
    } else if args[1] == "add" && args.len() == 3 {
        if let Err(error) = list.add(&args[2]) { eprintln!("{error}"); process::exit(1); }
    } else if args[1] == "done" && args.len() == 3 {
        let Ok(number) = args[2].parse::<usize>() else { eprintln!("no number: {}", args[2]); process::exit(1); };
        if let Err(error) = list.complete(number) { eprintln!("{error}"); process::exit(1); }
    } else {
        eprintln!("wrong command");
        process::exit(1);
    }
    if let Err(error) = storage::save("tasks.txt", &list) { eprintln!("{error}"); process::exit(1); }
}

// === accept: two functions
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;

const FILE: &str = "tasks.txt";

fn change(name: &str, argument: &str) -> Result<(), storage::StorageError> {
    let mut list = storage::load(FILE)?;
    if name == "add" {
        list.add(argument)?;
    } else {
        let number = argument.parse().unwrap_or(0);
        list.complete(number)?;
    }
    storage::save(FILE, &list)?;
    Ok(())
}
fn show() -> Result<(), storage::StorageError> {
    for line in storage::load(FILE)?.lines() { println!("{line}"); }
    Ok(())
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let result = match args.len() {
        2 if args[1] == "list" => show(),
        3 if args[1] == "add" || args[1] == "done" => change(&args[1], &args[2]),
        _ => { eprintln!("What do you want?"); process::exit(1); }
    };
    if let Err(error) = result {
        if let storage::StorageError::Io(_) = error { eprint!("{FILE}: "); }
        eprintln!("{error}");
        process::exit(1);
    }
}

// === accept: the commands are in the library
pub mod commands;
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::commands::{parse_command, run, FILE};
use task_tracker::storage::StorageError;

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}
// --- file: src/commands.rs
use crate::storage;
use crate::storage::StorageError;

pub const FILE: &str = "tasks.txt";

pub enum Command {
    Add(String),
    List,
    Done(usize),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

pub fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

// === accept: a longer message for the usage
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands:\n  add TEXT\n  list\n  done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === accept: the number as a u32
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<u32>() {
            Ok(number) => Ok(Command::Done(number as usize)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === accept: a set in the list
pub mod storage;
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === accept: collects the output first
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            let mut text = String::new();
            for line in list.lines() {
                text.push_str(&line);
                text.push('\n');
            }
            print!("{text}");
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === accept: exit in the middle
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let command = match parse_command(&args[1..]) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}");
            process::exit(1);
        }
    };
    if let Err(error) = run(command) {
        match error {
            StorageError::Io(error) => fail(&format!("cannot use {FILE}: {error}")),
            StorageError::Task(error) => fail(&error.to_string()),
        }
    }
}

// === accept: other modules in the program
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

mod other {
    pub const NOTHING: u32 = 0;
}

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let _ = other::NOTHING;
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: never saves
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: doesn't name the file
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&error.to_string()),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: another file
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "task.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: messages on the standard output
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    println!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: the exit code 0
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: the exit code 2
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(2);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: add prints something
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    println!("saved");
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: add joins the words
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if name == "add" && args.len() > 2 {
        return Ok(Command::Add(args[1..].join(" ")));
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: ignores more arguments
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: done with a word is task 0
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Ok(Command::Done(1)),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: a damaged file is replaced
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE).unwrap_or(task_tracker::tasks::TaskList::new());
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: panics for a mistake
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => panic!("{error}"),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: shows the error with Debug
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&format!("{error:?}")),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: list without the numbers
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            print!("{}", list.to_text());
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: panics without a command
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let name = &args[0];
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: nothing for an unknown command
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Ok(Command::List),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: a heading above the list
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
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            println!("Your tasks:");
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}

// === reject: the io error without its reason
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
    fn from(error: io::Error) -> StorageError {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> StorageError {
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
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(StorageError::Io(error)),
    };
    Ok(TaskList::from_text(&text)?)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
// --- file: src/main.rs
use std::env;
use std::process;
use task_tracker::storage::{self, StorageError};

const FILE: &str = "tasks.txt";

fn run(args: &[String]) -> Result<(), String> {
    let Some(name) = args.first() else {
        return Err(String::from("commands: add, done, list"));
    };
    match (name.as_str(), args.len()) {
        ("add", 2) => {
            let mut list = storage::load(FILE).map_err(message)?;
            list.add(&args[1]).map_err(|e| e.to_string())?;
            save(&list)
        }
        ("done", 2) => {
            let Ok(number) = args[1].parse::<usize>() else {
                return Err(format!("not a number: {}", args[1]));
            };
            let mut list = storage::load(FILE).map_err(message)?;
            list.complete(number).map_err(|e| e.to_string())?;
            save(&list)
        }
        ("list", 1) => {
            for line in storage::load(FILE).map_err(message)?.lines() {
                println!("{line}");
            }
            Ok(())
        }
        ("add" | "done" | "list", _) => Err(format!("wrong number of arguments for {name}")),
        _ => Err(format!("unknown command: {name}")),
    }
}

fn save(list: &task_tracker::tasks::TaskList) -> Result<(), String> {
    storage::save(FILE, list).map_err(|e| message(e.into()))
}

fn message(error: StorageError) -> String {
    match error {
        StorageError::Io(_) => format!("can't read {FILE}"),
        StorageError::Task(error) => error.to_string(),
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(message) = run(&args) {
        eprintln!("{message}");
        process::exit(1);
    }
}
