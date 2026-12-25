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
