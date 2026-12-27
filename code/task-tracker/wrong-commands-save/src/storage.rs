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
