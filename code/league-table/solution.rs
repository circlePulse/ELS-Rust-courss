use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goal_difference: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goal_difference.cmp(&self.goal_difference))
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
