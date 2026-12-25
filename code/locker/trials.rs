// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a match in put
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        match self.item {
            Some(_) => Some(item),
            None => {
                self.item = Some(item);
                None
            }
        }
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === accept: is_none first
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_none() {
            self.item = Some(item);
            None
        } else {
            Some(item)
        }
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === accept: if let in describe
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        if let Some(item) = &self.item {
            format!("Inside: {item}")
        } else {
            "The locker is empty.".to_string()
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === accept: a Vec
pub struct Locker {
    items: Vec<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.items.len() == 1 {
            return Some(item);
        }
        self.items.push(item);
        None
    }

    pub fn describe(&self) -> String {
        match self.items.get(0) {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.items.pop()
    }
}

// === accept: an enum of its own
enum State {
    Empty,
    Full(String),
}

pub struct Locker {
    state: State,
}

impl Locker {
    pub fn new() -> Locker {
        Locker { state: State::Empty }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        match &self.state {
            State::Full(_) => Some(item),
            State::Empty => {
                self.state = State::Full(item);
                None
            }
        }
    }

    pub fn describe(&self) -> String {
        match &self.state {
            State::Empty => String::from("The locker is empty."),
            State::Full(item) => format!("Inside: {item}"),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        match std::mem::replace(&mut self.state, State::Empty) {
            State::Empty => None,
            State::Full(item) => Some(item),
        }
    }
}

// === accept: the locker as an enum
pub enum Locker {
    Empty,
    Full(String),
}

impl Locker {
    pub fn new() -> Self {
        Self::Empty
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        match self {
            Locker::Full(_) => Some(item),
            Locker::Empty => {
                *self = Locker::Full(item);
                None
            }
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Locker::Empty => String::from("The locker is empty."),
            Locker::Full(item) => format!("Inside: {item}"),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        match std::mem::replace(self, Locker::Empty) {
            Locker::Empty => None,
            Locker::Full(item) => Some(item),
        }
    }
}

// === accept: mem::take
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        std::mem::take(&mut self.item)
    }
}

// === accept: mem::replace
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        std::mem::replace(&mut self.item, None)
    }
}

// === accept: takes and unwraps
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        if self.item.is_none() {
            return None;
        }
        let item = self.item.take().unwrap();
        Some(item)
    }
}

// === accept: as_ref
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match self.item.as_ref() {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === accept: a clone only for the text
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => {
                let mut text = String::from("Inside: ");
                text.push_str(&item.clone());
                text
            },
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === accept: Default
#[derive(Default)]
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: replaces the old item
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: returns the old item
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        let old = self.item.take();
        self.item = Some(item);
        old
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: the refused item is lost
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return None;
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: the item stays inside
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.clone()
    }
}

// === reject: clones, then empties
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        let item = self.item.clone();
        self.item = None;
        item
    }
}

// === reject: clones the refused item
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item.clone());
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: the item is lost
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item = None;
        None
    }
}

// === reject: an empty string means empty
pub struct Locker {
    item: String,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: String::new() }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if !self.item.is_empty() {
            return Some(item);
        }
        self.item = item;
        None
    }

    pub fn describe(&self) -> String {
        if self.item.is_empty() {
            return String::from("The locker is empty.");
        }
        format!("Inside: {}", self.item)
    }

    pub fn take_out(&mut self) -> Option<String> {
        if self.item.is_empty() {
            return None;
        }
        Some(std::mem::take(&mut self.item))
    }
}

// === reject: starts with something
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: Some(String::new()) }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: describe without the item
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(_) => String::from("Inside: something"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: describe prints quotes
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item:?}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: describe without a full stop
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty"),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: describe takes the item
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&mut self) -> String {
        match self.item.take() {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: room for two items
pub struct Locker {
    item: Option<String>,
    second: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None, second: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            if self.second.is_some() {
                return Some(item);
            }
            self.second = Some(item);
            return None;
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}

// === reject: take_out unwraps
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        Some(self.item.take().unwrap())
    }
}
