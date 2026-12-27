use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.rows * hall.seats_per_row {
        return None;
    }
    Some(sum)
}
