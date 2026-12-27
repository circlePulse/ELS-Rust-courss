// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: max from the standard library
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    *lengths.iter().max().unwrap()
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

// === accept: expect instead of assert
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    *lengths
        .iter()
        .max()
        .expect("there has to be at least one hike")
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

// === accept: a copy of each length
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for &length in lengths {
        if length > longest {
            longest = length;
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

// === accept: zip
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    if names.is_empty() {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (name, length) in names.iter().zip(lengths) {
        report.push_str(&format!("{name}: {length} m\n"));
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

// === accept: push_str in steps
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    if names.is_empty() {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (name, length) in names.iter().zip(lengths) {
        report.push_str(name);
        report.push_str(": ");
        report.push_str(&length.to_string());
        report.push_str(" m\n");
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

// === accept: if and else
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    let mut report = String::new();
    for (i, name) in names.iter().enumerate() {
        let line = format!("{name}: {} m\n", lengths[i]);
        report.push_str(&line);
    }
    if names.is_empty() {
        String::from("no hikes")
    } else {
        report
    }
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

// === accept: div_ceil
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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
    metres.div_ceil(1000) * 15
}

// === accept: a doc comment for everything
//! Lengths and times of hikes.

/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

/// Returns one line for each hike. Both slices have to have the same length.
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

// === accept: without the heading Examples
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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

// === accept: an example with assert!
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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
/// let time = walking_time(1200);
/// assert!(time == 30);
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

// === accept: a block comment
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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

/**
Returns the time for a hike in minutes. Each started kilometre takes 15 minutes.

```
assert_eq!(exercise::walking_time(1200), 30);
```
*/
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}

// === accept: marked as Rust
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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
/// ```rust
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

// === reject: only formatted
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(
        !lengths.is_empty(),
        "there has to be at least one hike"
    );
    let mut longest = lengths[0];
    for i in 0..lengths.len() {
        if lengths[i] > longest {
            longest = lengths[i];
        }
    }
    return longest;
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

// === reject: no doc comment for longest
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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

// === reject: no heading Panics
/// Returns the length of the longest hike. Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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

// === reject: no longer panics
/// Returns the length of the longest hike.
pub fn longest(lengths: &[u32]) -> u32 {
    let mut longest = 0;
    for length in lengths {
        if *length > longest {
            longest = *length;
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

// === reject: an ordinary comment
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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

// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
//
// # Examples
//
// ```
// use exercise::walking_time;
//
// assert_eq!(walking_time(1200), 30);
// ```
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}

// === reject: no example
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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

/// Returns the time for a hike in minutes.
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}

// === reject: an example without the function
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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
/// assert_eq!(2 * 15, 30);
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

// === reject: only an example
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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

/// ```
/// assert_eq!(exercise::walking_time(1200), 30);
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

// === reject: the example is not compared
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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
/// walking_time(1200);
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

// === reject: the comment is below the function
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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

pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}

// /// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
// ///
// /// # Examples
// ///
// /// ```
// /// use exercise::walking_time;
// ///
// /// assert_eq!(walking_time(1200), 30);
// /// ```

// === reject: full kilometres only
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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
    metres / 1000 * 15
}

// === reject: the report ends without a newline
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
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
    report.trim_end().to_string()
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

// === reject: nothing for no hikes
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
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

// === reject: turns the advice off
#![allow(clippy::all)]

/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &Vec<String>, lengths: &[u32]) -> String {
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

// === reject: allow above one function
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there has to be at least one hike");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

#[allow(clippy::ptr_arg)]
pub fn report(names: &Vec<String>, lengths: &[u32]) -> String {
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
