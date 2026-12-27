// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a table of prices
use exercise::parking_fee;

#[test]
fn prices() {
    for (minutes, price) in [(0, 0), (30, 0), (31, 3), (60, 3), (61, 6), (120, 6), (121, 9), (360, 18), (361, 20), (1440, 20)] {
        assert_eq!(parking_fee(minutes), price, "{minutes} minutes");
    }
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === accept: one test for each limit
use exercise::parking_fee;

#[test]
fn m30() {
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn m31() {
    assert_eq!(parking_fee(31), 3);
}

#[test]
fn m60() {
    assert_eq!(parking_fee(60), 3);
}

#[test]
fn m61() {
    assert_eq!(parking_fee(61), 6);
}

#[test]
fn m360() {
    assert_eq!(parking_fee(360), 18);
}

#[test]
fn m361() {
    assert_eq!(parking_fee(361), 20);
}

#[test]
fn m1440() {
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === accept: the fewest calls
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === accept: compares with its own function
use exercise::parking_fee;

fn expected(minutes: u32) -> u32 {
    if minutes <= 30 { 0 } else { (minutes.div_ceil(60) * 3).min(20) }
}

#[test]
fn every_minute() {
    for minutes in 0..=1440 {
        assert_eq!(parking_fee(minutes), expected(minutes), "{minutes}");
    }
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === accept: in a module
use exercise::parking_fee;

#[cfg(test)]
mod tests {
    use super::*;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}
#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}
}

// === accept: assert with ==
use exercise::parking_fee;

#[test]
fn all() {
    assert!(parking_fee(30) == 0);
    assert!(parking_fee(31) == 3);
    assert!(parking_fee(60) == 3);
    assert!(parking_fee(61) == 6);
    assert!(parking_fee(360) == 18);
    assert!(parking_fee(361) == 20);
    assert!(parking_fee(1440) == 20);
}
#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === accept: calls with the whole path
#[test]
fn prices() {
    assert_eq!(exercise::parking_fee(30), 0);
    assert_eq!(exercise::parking_fee(31), 3);
    assert_eq!(exercise::parking_fee(60), 3);
    assert_eq!(exercise::parking_fee(61), 6);
    assert_eq!(exercise::parking_fee(360), 18);
    assert_eq!(exercise::parking_fee(361), 20);
    assert_eq!(exercise::parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn too_long() {
    exercise::parking_fee(1441);
}

// === accept: the largest u32 panics
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

#[test]
#[should_panic]
fn far_too_long() {
    parking_fee(u32::MAX);
}

// === accept: catches the panic
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
fn too_long() {
    let result = std::panic::catch_unwind(|| parking_fee(1441));
    assert!(result.is_err());
}

// === accept: ranges of minutes
use exercise::parking_fee;

fn check(from: u32, to: u32, price: u32) {
    for m in from..=to { assert_eq!(parking_fee(m), price, "{m} minutes"); }
}
#[test]
fn free() { check(0, 30, 0); }
#[test]
fn hours() { check(31, 60, 3); check(61, 120, 6); check(121, 180, 9); check(301, 360, 18); }
#[test]
fn most() { check(361, 1440, 20); }
#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === accept: tests that return a Result
use exercise::parking_fee;

#[test]
fn prices() -> Result<(), String> {
    for (m, p) in [(30, 0), (31, 3), (60, 3), (90, 6), (360, 18), (400, 20), (1440, 20)] {
        if parking_fee(m) != p { return Err(format!("{m}: {}", parking_fee(m))); }
    }
    Ok(())
}
#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === reject: no tests
use exercise::parking_fee;

// nothing

// === reject: only the easy middle
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(10), 0);
    assert_eq!(parking_fee(45), 3);
    assert_eq!(parking_fee(90), 6);
    assert_eq!(parking_fee(700), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === reject: no test for the panic
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

// === reject: forgets the free time
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === reject: compares the function with itself
use exercise::parking_fee;

#[test]
fn same() {
    assert_eq!(parking_fee(30), parking_fee(30));
    assert_eq!(parking_fee(31), parking_fee(31));
    assert_eq!(parking_fee(60), parking_fee(60));
    assert_eq!(parking_fee(61), parking_fee(61));
    assert_eq!(parking_fee(360), parking_fee(360));
    assert_eq!(parking_fee(361), parking_fee(361));
    assert_eq!(parking_fee(1440), parking_fee(1440));
}
#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === reject: an empty loop
use exercise::parking_fee;

#[test]
fn all() {
    let prices: [(u32, u32); 0] = [];
    for (m, p) in prices {
        assert_eq!(parking_fee(m), p);
    }
}
#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === reject: everything in one test that should panic
use exercise::parking_fee;

#[test]
#[should_panic]
fn all() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
    parking_fee(1441);
}

// === reject: expects 6 for a full hour
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 6);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === reject: expects that half an hour costs 3
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 3);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === reject: expects 21 for seven hours
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 21);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === reject: expects a panic for a full day
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1440);
}

// === reject: asks for the text of the panic
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic(expected = "a day has only 1440 minutes")]
fn too_long() {
    parking_fee(1441);
}

// === reject: forgets the attribute
use exercise::parking_fee;

fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === reject: tests a function of its own
fn parking_fee(minutes: u32) -> u32 {
    assert!(minutes <= 1440);
    if minutes <= 30 { 0 } else { (minutes.div_ceil(60) * 3).min(20) }
}

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}

// === reject: too_long without should_panic
use exercise::parking_fee;

#[test]
fn prices() {
    assert_eq!(parking_fee(30), 0);
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
fn too_long() {
    parking_fee(1441);
}

// === reject: only comparisons with a greater sign
use exercise::parking_fee;

#[test]
fn rises() {
    assert!(parking_fee(31) > parking_fee(30));
    assert!(parking_fee(61) > parking_fee(60));
    assert!(parking_fee(1440) <= 20);
}
#[test]
#[should_panic]
fn too_long() {
    parking_fee(1441);
}
