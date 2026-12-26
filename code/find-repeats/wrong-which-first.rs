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
