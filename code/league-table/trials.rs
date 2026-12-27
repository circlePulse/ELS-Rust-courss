// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a match for each step
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        match other.points.cmp(&self.points) {
            Ordering::Equal => match other.goals.cmp(&self.goals) {
                Ordering::Equal => self.name.cmp(&other.name),
                order => order,
            },
            order => order,
        }
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === accept: if and return
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.points != other.points {
            return other.points.cmp(&self.points);
        }
        if self.goals != other.goals {
            return other.goals.cmp(&self.goals);
        }
        self.name.cmp(&other.name)
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === accept: reverse
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        self.points
            .cmp(&other.points)
            .then(self.goals.cmp(&other.goals))
            .reverse()
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === accept: then_with
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then_with(|| other.goals.cmp(&self.goals))
            .then_with(|| self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === accept: Reverse in a tuple
use std::cmp::{Ordering, Reverse};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        let mine = (Reverse(self.points), Reverse(self.goals), &self.name);
        let theirs = (Reverse(other.points), Reverse(other.goals), &other.name);
        mine.cmp(&theirs)
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === accept: truncate
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    sorted.truncate(n);
    sorted
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === accept: a loop with push
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    let mut result = Vec::new();
    for team in sorted {
        if result.len() < n {
            result.push(team);
        }
    }
    result
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === accept: a BTreeSet
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let sorted: std::collections::BTreeSet<&Team> = teams.iter().collect();
    sorted.into_iter().take(n).cloned().collect()
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === accept: counts the better teams
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    for team in teams {
        if team.name == name {
            let mut place = 1;
            for other in teams {
                if other < team {
                    place += 1;
                }
            }
            return Some(place);
        }
    }
    None
}

// === accept: position
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    top(teams, teams.len()).iter().position(|team| team.name == name).map(|i| i + 1)
}

// === accept: PartialEq by hand
use std::cmp::Ordering;

#[derive(Debug, Clone, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl PartialEq for Team {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: the derived order
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}





pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: the fields in the right order, but the smallest first
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Team {
    pub points: u32,
    pub goals: i32,
    pub name: String,
}





pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: everything turned around, the name too
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(other.name.cmp(&self.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: without the name
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: without the goals
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: goals before points
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .goals
            .cmp(&self.goals)
            .then(other.points.cmp(&self.points))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: fewer goals first
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(self.goals.cmp(&other.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: subtracts the goals
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.abs().cmp(&self.goals.abs()))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: top panics if there are too few teams
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    sorted[..n].to_vec()
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: top doesn't sort
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    teams[..n.min(teams.len())].to_vec()
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: top returns the last ones
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    sorted[teams.len() - n.min(teams.len())..].to_vec()
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: place starts at 0
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i);
        }
    }
    None
}

// === reject: place in the unsorted list
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    for (i, team) in teams.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}

// === reject: place finds part of a name
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name.contains(name) {
            return Some(i + 1);
        }
    }
    None
}

// === reject: partial_cmp has another order
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goals: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goals.cmp(&self.goals))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.points.cmp(&other.points))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}
