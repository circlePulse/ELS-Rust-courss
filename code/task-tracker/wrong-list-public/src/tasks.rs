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
