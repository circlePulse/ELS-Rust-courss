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
