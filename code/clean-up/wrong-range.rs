/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for i in 0..lengths.len() {
        if lengths[i] > longest {
            longest = lengths[i];
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    if names.is_empty() {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (i, name) in names.iter().enumerate() {
        report.push_str(&format!("{name}: {} m\n", lengths[i]));
    }
    report
}

/// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
///
/// # Examples
///
/// ```
/// use exercise::walking_time;
///
/// assert_eq!(walking_time(1200), 30);
/// ```
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}
