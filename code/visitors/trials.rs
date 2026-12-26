// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: in_order with &mut self
pub struct Visitors { names: Vec<String> }
impl Visitors {
    pub fn new() -> Self { Self { names: vec![] } }
    pub fn arrive(&mut self, name: &str) -> bool { if self.names.contains(&name.to_string()) { return false; } self.names.push(name.to_string()); true }
    pub fn count(&self) -> usize { self.names.len() }
    pub fn in_order(&mut self) -> Vec<String> { self.names.sort(); self.names.clone() }
}

// === reject: one string with commas
pub struct Visitors { names: String, n: usize }
impl Visitors {
    pub fn new() -> Self { Self { names: String::from(","), n: 0 } }
    pub fn arrive(&mut self, name: &str) -> bool { if self.names.contains(&format!(",{name},")) { return false; } self.names.push_str(name); self.names.push(','); self.n += 1; true }
    pub fn count(&self) -> usize { self.n }
    pub fn in_order(&self) -> Vec<String> { let mut v = Vec::new(); if self.n > 0 { for n in self.names[1..self.names.len() - 1].split(',') { v.push(n.to_string()); } } v.sort(); v }
}

// === reject: one string with newlines
pub struct Visitors { names: String, n: usize }
impl Visitors {
    pub fn new() -> Self { Self { names: String::from("\n"), n: 0 } }
    pub fn arrive(&mut self, name: &str) -> bool { if self.names.contains(&format!("\n{name}\n")) { return false; } self.names.push_str(name); self.names.push('\n'); self.n += 1; true }
    pub fn count(&self) -> usize { self.n }
    pub fn in_order(&self) -> Vec<String> { let mut v = Vec::new(); if self.n > 0 { for n in self.names[1..self.names.len() - 1].split('\n') { v.push(n.to_string()); } } v.sort(); v }
}

// === accept: a Vec that is sorted at the end
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        for other in &self.names {
            if other == name {
                return false;
            }
        }
        self.names.push(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.names.clone();
        list.sort();
        list
    }
}

// === accept: a HashSet that is sorted at the end
use std::collections::HashSet;

pub struct Visitors {
    names: HashSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: HashSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_string())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.push(name.clone());
        }
        list.sort();
        list
    }
}

// === accept: a Vec that is always sorted
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        let mut place = 0;
        while place < self.names.len() && self.names[place].as_str() < name {
            place += 1;
        }
        if place < self.names.len() && self.names[place] == name {
            return false;
        }
        self.names.insert(place, name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        self.names.to_vec()
    }
}

// === accept: contains with a String
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        let name = name.to_string();
        let new = !self.names.contains(&name);
        if new {
            self.names.push(name);
        }
        new
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.names.clone();
        list.sort();
        list
    }
}

// === accept: a BTreeMap that counts visits
use std::collections::BTreeMap;

pub struct Visitors {
    visits: BTreeMap<String, u32>,
}

impl Visitors {
    pub fn new() -> Self {
        Visitors { visits: BTreeMap::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        let count = self.visits.entry(name.to_string()).or_insert(0);
        *count += 1;
        *count == 1
    }

    pub fn count(&self) -> usize {
        self.visits.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for (name, _) in &self.visits {
            list.push(name.to_string());
        }
        list
    }
}

// === accept: a HashMap with bool values
use std::collections::HashMap;

pub struct Visitors {
    names: HashMap<String, bool>,
}

impl Visitors {
    pub fn new() -> Self {
        Visitors { names: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_string(), true).is_none()
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for (name, _) in &self.names {
            list.push(name.clone());
        }
        list.sort();
        list
    }
}

// === accept: binary_search
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        match self.names.binary_search(&name.to_string()) {
            Ok(_) => false,
            Err(place) => {
                self.names.insert(place, name.to_string());
                true
            }
        }
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        self.names.clone()
    }
}

// === accept: collect
use std::collections::BTreeSet;

pub struct Visitors {
    names: BTreeSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: BTreeSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_string())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        self.names.iter().cloned().collect()
    }
}

// === accept: sorts after every arrival
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        if self.names.iter().any(|other| other == name) {
            return false;
        }
        self.names.push(name.to_string());
        self.names.sort();
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        self.names.clone()
    }
}

// === accept: a set and a list
use std::collections::HashSet;

pub struct Visitors {
    seen: HashSet<String>,
    list: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { seen: HashSet::new(), list: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        let new = self.seen.insert(name.to_string());
        if new {
            self.list.push(name.to_string());
        }
        new
    }

    pub fn count(&self) -> usize {
        self.list.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.list.clone();
        list.sort();
        list
    }
}

// === accept: a VecDeque
use std::collections::VecDeque;

pub struct Visitors {
    names: VecDeque<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: VecDeque::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        for other in &self.names {
            if other == name {
                return false;
            }
        }
        self.names.push_back(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::from(self.names.clone());
        list.sort();
        list
    }
}

// === reject: in the order of arrival
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        for other in &self.names {
            if other == name {
                return false;
            }
        }
        self.names.push(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        self.names.clone()
    }
}

// === reject: a HashSet that isn't sorted
use std::collections::HashSet;

pub struct Visitors {
    names: HashSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: HashSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_string())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.push(name.clone());
        }
        list
    }
}

// === reject: lets everybody in twice
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.push(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.names.clone();
        list.sort();
        list
    }
}

// === reject: says false, but adds the name
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        let mut new = true;
        for other in &self.names {
            if other == name {
                new = false;
            }
        }
        self.names.push(name.to_string());
        new
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.names.clone();
        list.sort();
        list
    }
}

// === reject: always true
use std::collections::BTreeSet;

pub struct Visitors {
    names: BTreeSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: BTreeSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.push(name.clone());
        }
        list
    }
}

// === reject: the wrong way round
use std::collections::BTreeSet;

pub struct Visitors {
    names: BTreeSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: BTreeSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        !self.names.insert(name.to_string())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.push(name.clone());
        }
        list
    }
}

// === reject: counts every arrival
use std::collections::BTreeSet;

pub struct Visitors {
    names: BTreeSet<String>,
    arrivals: usize,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: BTreeSet::new(), arrivals: 0 }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.arrivals += 1;
        self.names.insert(name.to_string())
    }

    pub fn count(&self) -> usize {
        self.arrivals
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.push(name.clone());
        }
        list
    }
}

// === reject: compares only with the last one
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        if let Some(last) = self.names.last() {
            if last == name {
                return false;
            }
        }
        self.names.push(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.names.clone();
        list.sort();
        list
    }
}

// === reject: ignores upper and lower case
use std::collections::BTreeSet;

pub struct Visitors {
    names: BTreeSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: BTreeSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_lowercase())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.push(name.clone());
        }
        list
    }
}

// === reject: trims the names
use std::collections::BTreeSet;

pub struct Visitors {
    names: BTreeSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: BTreeSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.trim().to_string())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.push(name.clone());
        }
        list
    }
}

// === reject: backwards
use std::collections::BTreeSet;

pub struct Visitors {
    names: BTreeSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: BTreeSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_string())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.insert(0, name.clone());
        }
        list
    }
}

// === reject: sorts without upper and lower case
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        for other in &self.names {
            if other == name {
                return false;
            }
        }
        self.names.push(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.names.clone();
        list.sort_by_key(|name| name.to_lowercase());
        list
    }
}

// === reject: in_order empties the list
pub struct Visitors {
    names: std::cell::RefCell<Vec<String>>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: std::cell::RefCell::new(Vec::new()) }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        let names = self.names.get_mut();
        if names.iter().any(|other| other == name) {
            return false;
        }
        names.push(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.borrow().len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.names.take();
        list.sort();
        list
    }
}
