use exercise::{place, top, Team};
use std::cmp::Ordering;

fn team(name: &str, points: u32, goal_difference: i32) -> Team {
    Team { name: name.to_string(), points, goal_difference }
}

fn names(teams: &[Team]) -> Vec<String> {
    let mut names = Vec::new();
    for team in teams {
        names.push(team.name.clone());
    }
    names
}

// From the first place to the last one.
fn league() -> Vec<Team> {
    vec![team("Oslo", 30, 5), team("Cork", 21, 12), team("Bern", 21, 3), team("Bonn", 21, 3), team("Gent", 21, 3), team("Lima", 21, -4), team("Aden", 9, 40), team("Bari", 9, -4), team("Baku", 0, 0), team("Zoar", 0, -40)]
}

#[test]
fn team_compares_points_then_goal_difference_then_the_name() {
    let league = league();
    for (i, a) in league.iter().enumerate() {
        for (k, b) in league.iter().enumerate() {
            assert_eq!(a.cmp(b), i.cmp(&k), "cmp of {a:?} and {b:?}");
            assert_eq!(a.partial_cmp(b), Some(i.cmp(&k)), "partial_cmp of {a:?} and {b:?}");
            assert_eq!(a < b, i < k, "whether {a:?} < {b:?}");
            assert_eq!(a == b, i == k, "whether {a:?} == {b:?}");
        }
    }
    assert_eq!(team("Oslo", 30, 5).cmp(&team("Oslo", 30, 5)), Ordering::Equal, "cmp of two equal teams");
    assert!(team("Oslo", u32::MAX, i32::MIN) < team("Cork", 0, i32::MAX), "a team with the most points possible comes first");
    assert!(team("Oslo", 3, i32::MAX) < team("Cork", 3, i32::MIN), "with equal points, a team with the highest goal difference possible comes first");
}

#[test]
fn top_returns_the_first_teams_in_order() {
    let sorted = league();
    let mut mixed = Vec::new();
    for i in 0..sorted.len() {
        mixed.push(sorted[(i * 3 + 4) % sorted.len()].clone());
    }
    let before = mixed.clone();
    for n in 0..=sorted.len() {
        assert_eq!(names(&top(&mixed, n)), names(&sorted[..n]), "the names in top(teams, {n}) with 10 teams");
        assert_eq!(top(&mixed, n), sorted[..n], "top(teams, {n}) with 10 teams");
    }
    for n in [11, 100, usize::MAX] {
        assert_eq!(names(&top(&mixed, n)), names(&sorted), "the names in top(teams, {n}) with only 10 teams");
    }
    assert_eq!(mixed, before, "the teams after top()");
    assert_eq!(top(&[], 3), [], "top() without any teams");
}

#[test]
fn place_starts_at_1() {
    let sorted = league();
    let mut mixed = Vec::new();
    for i in 0..sorted.len() {
        mixed.push(sorted[(i * 7 + 5) % sorted.len()].clone());
    }
    for (i, team) in sorted.iter().enumerate() {
        assert_eq!(place(&mixed, &team.name), Some(i + 1), "place(teams, {:?})", team.name);
    }
    for name in ["Rome", "", "oslo", "Osl", "Oslo "] {
        assert_eq!(place(&mixed, name), None, "place(teams, {name:?}), a team that isn't in the league");
    }
    assert_eq!(place(&[], "Oslo"), None, "place() without any teams");
}
