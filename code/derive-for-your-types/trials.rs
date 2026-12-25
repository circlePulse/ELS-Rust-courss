// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: the derive line in several lines
#[derive(Debug)]
#[derive(Clone, Copy)]
#[derive(PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === accept: another order of traits
#[derive(PartialEq, Copy, Clone, Debug)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === accept: the fields in another order
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub y: i32,
    pub x: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub end: Position,
    pub start: Position,
    pub name: String,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === accept: Eq as well
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === accept: clones, then swaps
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    let mut back = route.clone();
    back.start = route.end;
    back.end = route.start;
    back
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === accept: clones, then swaps with a variable
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    let mut back = route.clone();
    let start = back.start;
    back.start = back.end;
    back.end = start;
    back
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === accept: mem::swap
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    let mut back = route.clone();
    std::mem::swap(&mut back.start, &mut back.end);
    back
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === accept: variables with the names of the fields
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    let name = route.name.to_string();
    let start = route.end;
    let end = route.start;
    Route { name, start, end }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === accept: the rest of the fields from a clone
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route { start: route.end, end: route.start, ..route.clone() }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === accept: new positions
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: format!("{}", route.name),
        start: Position { x: route.end.x, y: route.end.y },
        end: Position { x: route.start.x, y: route.start.y },
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === accept: compares the numbers
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start.x == route.end.x && route.start.y == route.end.y
}

// === accept: compares with the way back
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    *route == way_back(route)
}

// === accept: an if for each
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    if route.start != route.end {
        return false;
    }
    true
}

// === reject: forgets PartialEq for Route
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === reject: forgets Debug for Position
#[derive(Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === reject: Route can be copied
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === reject: Route without Clone
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === reject: moves the name out
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name,
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === reject: the same direction
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.start,
        end: route.end,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === reject: starts and ends at the same place
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.end,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === reject: the name is lost
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: String::new(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === reject: changes the name
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: format!("{} back", route.name),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === reject: trims the name
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.trim().to_string(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}

// === reject: compares only x
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start.x == route.end.x
}

// === reject: compares the sum
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start.x + route.start.y == route.end.x + route.end.y
}

// === reject: compares the distance from zero
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start.x.abs() == route.end.x.abs() && route.start.y.abs() == route.end.y.abs()
}

// === reject: the opposite
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start != route.end
}
