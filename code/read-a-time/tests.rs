use exercise::{duration, minutes};

fn error(message: String) -> Result<u32, String> {
    Err(message)
}

#[test]
fn minutes_works_for_every_time_of_the_day() {
    for hour in 0..24u32 {
        for minute in 0..60u32 {
            let time = format!("{hour}:{minute:02}");
            let result: Result<u32, String> = minutes(&time);
            assert_eq!(result, Ok(hour * 60 + minute), "minutes({time:?})");
        }
    }
}

#[test]
fn minutes_accepts_leading_zeros_and_single_digits() {
    for (time, expected) in [("08:05", 485), ("8:5", 485), ("0:0", 0), ("00:00", 0), ("008:005", 485)] {
        assert_eq!(minutes(time), Ok(expected), "minutes({time:?})");
    }
}

#[test]
fn minutes_needs_a_colon() {
    for time in ["245", "", "2.45", "noon", " ", "2;45", "é", "{time}"] {
        assert_eq!(minutes(time), error(format!("there is no colon in {time}")), "minutes({time:?})");
    }
}

#[test]
fn minutes_needs_two_numbers() {
    for (time, wrong) in [("x:45", "x"), ("2:x", "x"), ("x:y", "x"), (":45", ""), ("2:", ""), (":", ""), ("2:4:5", "4:5"), (" 2:45", " 2"), ("2: 45", " 45"), ("-2:45", "-2"), ("2:-45", "-45"), ("2:45pm", "45pm"), ("99:x", "x"), ("x:99", "x"), ("4294967296:0", "4294967296"), ("2::45", ":45"), ("zwölf:45", "zwölf")] {
        assert_eq!(minutes(time), error(format!("not a number: {wrong}")), "minutes({time:?})");
    }
}

#[test]
fn minutes_checks_the_range() {
    for time in ["24:00", "25:10", "2:60", "2:99", "24:60", "100:0", "0:60", "23:60", "256:0", "0:256", "4294967295:0", "0:4294967295", "71582788:0", "024:00"] {
        assert_eq!(minutes(time), error(format!("there is no time {time}")), "minutes({time:?})");
    }
}

#[test]
fn duration_is_the_difference() {
    for (start, end, expected) in [("9:00", "10:30", 90), ("9:50", "10:10", 20), ("0:00", "23:59", 1439), ("7:15", "7:15", 0), ("7:15", "7:16", 1), ("08:00", "9:5", 65)] {
        let result: Result<u32, String> = duration(start, end);
        assert_eq!(result, Ok(expected), "duration({start:?}, {end:?})");
    }
}

#[test]
fn duration_refuses_an_end_before_the_start() {
    for (start, end) in [("10:30", "9:00"), ("7:16", "7:15"), ("23:59", "0:00"), ("10:10", "9:50")] {
        assert_eq!(duration(start, end), error("the end is before the start".to_string()), "duration({start:?}, {end:?})");
    }
}

#[test]
fn duration_passes_on_the_errors() {
    for (start, end, message) in [
        ("900", "10:00", "there is no colon in 900"), ("9:00", "1000", "there is no colon in 1000"), ("9:x", "1000", "not a number: x"),
        ("24:00", "x", "there is no time 24:00"), ("9:00", "9:60", "there is no time 9:60"), ("9:00", "x:0", "not a number: x"), ("23:00", "8:", "not a number: "),
    ] {
        assert_eq!(duration(start, end), error(message.to_string()), "duration({start:?}, {end:?})");
    }
}
