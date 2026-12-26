// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: berth_of with &mut self
use std::collections::HashMap;
pub struct Harbour { berths: HashMap<String, u32> }
impl Harbour {
    pub fn new() -> Self { let berths = HashMap::new(); Harbour { berths } }
    pub fn arrive(&mut self, name: &str, new: u32) -> Option<u32> {
        if let Some(berth) = self.berths.get_mut(name) { let old = *berth; *berth = new; Some(old) }
        else { self.berths.entry(name.to_string()).or_insert(new); None }
    }
    pub fn berth_of(&mut self, name: &str) -> Option<u32> { if self.berths.contains_key(name) { Some(self.berths[name]) } else { None } }
    pub fn leave(&mut self, name: &str) -> bool {
        if self.berths.contains_key(name) { self.berths.remove(name); return true; }
        false
    }
}

// === reject: the list keeps old entries, leave removes one
pub struct Harbour { boats: Vec<(String, u32)> }
impl Harbour {
    pub fn new() -> Self { Self { boats: vec![] } }
    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> { let old = self.berth_of(name); self.boats.insert(0, (name.to_string(), berth)); old }
    pub fn berth_of(&self, name: &str) -> Option<u32> { for (n, b) in &self.boats { if n == name { return Some(*b); } } None }
    pub fn leave(&mut self, name: &str) -> bool { for i in 0..self.boats.len() { if self.boats[i].0 == name { self.boats.remove(i); return true; } } false }
}

// === reject: leave also removes the neighbours at the berth
use std::collections::HashMap;
pub struct Harbour { berths: HashMap<String, u32> }
impl Harbour {
    pub fn new() -> Self { Self { berths: HashMap::new() } }
    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> { self.berths.insert(name.to_string(), berth) }
    pub fn berth_of(&self, name: &str) -> Option<u32> { self.berths.get(name).copied() }
    pub fn leave(&mut self, name: &str) -> bool { match self.berths.remove(name) { Some(b) => { self.berths.retain(|_, o| *o != b); true } None => false } }
}

// === accept: a match for the berth
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        match self.berths.get(name) {
            Some(berth) => Some(*berth),
            None => None,
        }
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === accept: a list of tuples
pub struct Harbour {
    boats: Vec<(String, u32)>,
}

impl Harbour {
    pub fn new() -> Self {
        Harbour { boats: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        for boat in &mut self.boats {
            if boat.0 == name {
                let old = boat.1;
                boat.1 = berth;
                return Some(old);
            }
        }
        self.boats.push((name.to_string(), berth));
        None
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        for (other, berth) in &self.boats {
            if other == name {
                return Some(*berth);
            }
        }
        None
    }

    pub fn leave(&mut self, name: &str) -> bool {
        for i in 0..self.boats.len() {
            if self.boats[i].0 == name {
                self.boats.remove(i);
                return true;
            }
        }
        false
    }
}

// === accept: remove first, then insert
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        let old = self.berths.remove(name);
        self.berths.insert(String::from(name), berth);
        old
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === accept: contains_key in leave
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        if self.berths.contains_key(name) {
            self.berths.remove(name);
            return true;
        }
        false
    }
}

// === accept: compares the length
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        let before = self.berths.len();
        self.berths.remove(name);
        self.berths.len() < before
    }
}

// === accept: the full path instead of use
pub struct Harbour {
    berths: std::collections::HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: std::collections::HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === accept: a BTreeMap
use std::collections::BTreeMap;

pub struct Harbour {
    berths: BTreeMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: BTreeMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === accept: if let in leave
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        if let Some(_) = self.berths.remove(name) {
            true
        } else {
            false
        }
    }
}

// === accept: get_mut in arrive
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        if let Some(old) = self.berths.get_mut(name) {
            let before = *old;
            *old = berth;
            return Some(before);
        }
        self.berths.insert(name.to_string(), berth);
        None
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === accept: an Option as the value
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, Option<u32>>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), Some(berth)).flatten()
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied().flatten()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.insert(name.to_string(), None).flatten().is_some()
    }
}

// === accept: two lists
pub struct Harbour {
    names: Vec<String>,
    berths: Vec<u32>,
}

impl Harbour {
    fn index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|other| other == name)
    }
}

impl Harbour {
    pub fn new() -> Self {
        Harbour { names: vec![], berths: vec![] }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        match self.index(name) {
            Some(i) => {
                let old = self.berths[i];
                self.berths[i] = berth;
                Some(old)
            }
            None => {
                self.names.push(name.to_string());
                self.berths.push(berth);
                None
            }
        }
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.index(name).map(|i| self.berths[i])
    }

    pub fn leave(&mut self, name: &str) -> bool {
        if let Some(i) = self.index(name) {
            self.names.remove(i);
            self.berths.remove(i);
            true
        } else {
            false
        }
    }
}

// === reject: arrive returns the new berth
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth);
        self.berth_of(name)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === reject: arrive always returns None
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth);
        None
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === reject: a boat stays at its first berth
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        if let Some(old) = self.berth_of(name) {
            return Some(old);
        }
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === reject: a new boat pushes another one out
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        let mut others = HashMap::new();
        for (other, taken) in &self.berths {
            if *taken != berth || other == name {
                others.insert(other.clone(), *taken);
            }
        }
        self.berths = others;
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === reject: berth 0 means nothing
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        let berth = self.berths.get(name).copied().unwrap_or(0);
        if berth == 0 { None } else { Some(berth) }
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === reject: panics for an unknown boat
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        Some(self.berths[name])
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}

// === reject: leave always returns true
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name);
        true
    }
}

// === reject: leave only looks
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.contains_key(name)
    }
}

// === reject: everyone leaves
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        let there = self.berths.contains_key(name);
        self.berths.clear();
        there
    }
}

// === reject: ignores capital letters
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_lowercase(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(&name.to_lowercase()).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(&name.to_lowercase()).is_some()
    }
}

// === reject: trims the names
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.trim().to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name.trim()).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name.trim()).is_some()
    }
}

// === reject: the old entry stays in the list
pub struct Harbour {
    boats: Vec<(String, u32)>,
}

impl Harbour {
    pub fn new() -> Self {
        Harbour { boats: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        let old = self.berth_of(name);
        self.boats.push((name.to_string(), berth));
        old
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        for (other, berth) in &self.boats {
            if other == name {
                return Some(*berth);
            }
        }
        None
    }

    pub fn leave(&mut self, name: &str) -> bool {
        for i in 0..self.boats.len() {
            if self.boats[i].0 == name {
                self.boats.remove(i);
                return true;
            }
        }
        false
    }
}
