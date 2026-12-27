// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a VecDeque
use std::collections::VecDeque;

pub struct History<T> {
    entries: VecDeque<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.pop_front();
        }
        self.entries.push_back(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.back()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop_back()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === accept: push first, then remove
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        self.entries.push(value);
        if self.entries.len() > self.limit {
            self.entries.remove(0);
        }
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === accept: a loop for contains
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        for entry in &self.entries {
            if entry == value {
                return true;
            }
        }
        false
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === accept: the newest first
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self { entries: vec![], limit }
    }

    pub fn push(&mut self, value: T) {
        self.entries.insert(0, value);
        if self.entries.len() > self.limit {
            self.entries.pop();
        }
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.first()
    }

    pub fn undo(&mut self) -> Option<T> {
        if self.entries.is_empty() {
            None
        } else {
            Some(self.entries.remove(0))
        }
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === accept: default writes the fields
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self { entries: Vec::new(), limit: 10 }
    }
}

// === accept: where in the impl
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T> History<T>
where
    T: PartialEq,
{
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === accept: the bound on the method
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T> History<T> {
    pub fn contains(&self, value: &T) -> bool
    where
        T: PartialEq,
    {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === accept: get for the last one
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        if self.entries.is_empty() {
            return None;
        }
        self.entries.get(self.entries.len() - 1)
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === accept: a room for the values from the start
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::with_capacity(limit),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === accept: a vector of options
pub struct History<T> {
    entries: Vec<Option<T>>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self { entries: Vec::new(), limit }
    }

    pub fn push(&mut self, value: T) {
        while self.entries.len() >= self.limit {
            self.entries.remove(0);
        }
        self.entries.push(Some(value));
    }

    pub fn latest(&self) -> Option<&T> {
        match self.entries.last() {
            Some(Some(value)) => Some(value),
            _ => None,
        }
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()?
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        for entry in &self.entries {
            if let Some(entry) = entry && entry == value {
                return true;
            }
        }
        false
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: never removes anything
pub struct History<T> {
    entries: Vec<T>,
    pub limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: a full history ignores new values
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() < self.limit {
            self.entries.push(value);
        }
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: removes the newest value if it is full
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.pop();
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: a full history starts from the beginning
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.clear();
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: room for one more
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() > self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: the derived Default
#[derive(Default)]
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

// === reject: undo returns the oldest
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        if self.entries.is_empty() { None } else { Some(self.entries.remove(0)) }
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: latest returns the oldest
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.first()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: contains only looks at the newest
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.last() == Some(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: all methods ask for PartialEq
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T: PartialEq> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: undo clones the value
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T: Clone> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        let last = self.entries.last().cloned();
        self.entries.pop();
        last
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T: Clone> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: Default has room for 100
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(100)
    }
}

// === reject: Default only for i32
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl Default for History<i32> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: the same value again isn't added
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T: PartialEq> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.contains(&value) {
            return;
        }
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T: PartialEq> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: contains asks for Clone too
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq + Clone> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: contains asks for Debug too
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq + std::fmt::Debug> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === reject: the limit as a u8
pub struct History<T> {
    entries: Vec<T>,
    limit: u8,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit: limit as u8,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit as usize {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}

// === accept: a chain of boxes
struct Entry<T> {
    value: T,
    before: Option<Box<Entry<T>>>,
}

pub struct History<T> {
    newest: Option<Box<Entry<T>>>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self { newest: None, limit }
    }

    pub fn push(&mut self, value: T) {
        let before = self.newest.take();
        self.newest = Some(Box::new(Entry { value, before }));
        let mut last = self.newest.as_mut().unwrap();
        for _ in 1..self.limit {
            match last.before {
                Some(ref mut entry) => last = entry,
                None => return,
            }
        }
        last.before = None;
    }

    pub fn latest(&self) -> Option<&T> {
        self.newest.as_ref().map(|entry| &entry.value)
    }

    pub fn undo(&mut self) -> Option<T> {
        let entry = *self.newest.take()?;
        self.newest = entry.before;
        Some(entry.value)
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        let mut next = &self.newest;
        while let Some(entry) = next {
            if entry.value == *value {
                return true;
            }
            next = &entry.before;
        }
        false
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}
