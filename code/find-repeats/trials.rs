// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: contains, then insert
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if seen.contains(number) {
            return Some(*number);
        }
        seen.insert(*number);
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === accept: a set of references
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === accept: a Vec instead of a set
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = Vec::new();
    for number in numbers {
        if seen.contains(number) {
            return Some(*number);
        }
        seen.push(*number);
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === accept: slices of what came before
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    for (i, number) in numbers.iter().enumerate() {
        if numbers[..i].contains(number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === accept: compares the length
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for (i, number) in numbers.iter().enumerate() {
        seen.insert(number);
        if seen.len() == i {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === accept: find
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    numbers.iter().copied().find(|number| !seen.insert(*number))
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === accept: a Position that is Copy
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut now = Position { x: 0, y: 0 };
    let mut all = HashSet::new();
    all.insert(now);
    for step in path.chars() {
        if step == 'N' {
            now.y += 1;
        } else if step == 'S' {
            now.y -= 1;
        } else if step == 'E' {
            now.x += 1;
        } else if step == 'W' {
            now.x -= 1;
        }
        all.insert(now);
    }
    all
}

// === accept: bytes
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.bytes() {
        match step {
            b'N' => y += 1,
            b'S' => y -= 1,
            b'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === accept: every direction and an empty arm
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            'W' => x -= 1,
            _ => {}
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === accept: another order of the fields
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(Eq, Hash, PartialEq, Clone, Debug)]
pub struct Position {
    pub y: i32,
    pub x: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === accept: a function that takes one step
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

fn step(from: (i32, i32), direction: char) -> (i32, i32) {
    let (x, y) = from;
    match direction {
        'N' => (x, y + 1),
        'E' => (x + 1, y),
        'S' => (x, y - 1),
        _ => (x - 1, y),
    }
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut place = (0, 0);
    let mut positions = HashSet::from([Position { x: 0, y: 0 }]);
    for direction in path.chars() {
        place = step(place, direction);
        positions.insert(Position { x: place.0, y: place.1 });
    }
    positions
}

// === reject: the smallest repeat
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut sorted = numbers.to_vec();
    sorted.sort();
    for i in 1..sorted.len() {
        if sorted[i] == sorted[i - 1] {
            return Some(sorted[i]);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === reject: the first number that appears again later
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    for (i, number) in numbers.iter().enumerate() {
        if numbers[i + 1..].contains(number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === reject: only neighbours
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    for i in 1..numbers.len() {
        if numbers[i] == numbers[i - 1] {
            return Some(numbers[i]);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === reject: the last repeat
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    let mut found = None;
    for number in numbers {
        if !seen.insert(*number) {
            found = Some(*number);
        }
    }
    found
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === reject: the first new number
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === reject: 0 instead of None
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    Some(0)
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === reject: the start is missing
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === reject: the last position is missing
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        positions.insert(Position { x, y });
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
    }
    positions
}

// === reject: north and south mixed up
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y -= 1,
            'S' => y += 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === reject: x and y mixed up
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x: y, y: x });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x: y, y: x });
    }
    positions
}

// === reject: only the end
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
    }
    positions.insert(Position { x, y });
    positions
}

// === reject: each step starts at 0
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        x = 0;
        y = 0;
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}

// === reject: no derive line
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}
