// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: let else three times
pub fn minutes(time: &str) -> Result<u32, String> {
    let Some((hour, minute)) = time.split_once(':') else {
        return Err(format!("there is no colon in {time}"));
    };
    let Ok(h) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(m) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if h >= 24 || m >= 60 {
        return Err(format!("there is no time {time}"));
    }
    Ok(h * 60 + m)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === accept: a function for the numbers
fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(":").ok_or(format!("there is no colon in {time}"))?;
    let (hour, minute) = (number(hour)?, number(minute)?);
    if hour < 24 && minute < 60 { Ok(hour * 60 + minute) } else { Err(format!("there is no time {time}")) }
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === accept: find and slices
pub fn minutes(time: &str) -> Result<u32, String> {
    let colon = match time.find(':') {
        Some(colon) => colon,
        None => return Err(format!("there is no colon in {time}")),
    };
    let first = &time[..colon];
    let second = &time[colon + 1..];
    let Ok(hour) = first.parse::<u32>() else { return Err(format!("not a number: {first}")) };
    let Ok(minute) = second.parse::<u32>() else { return Err(format!("not a number: {second}")) };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === accept: map_err and closures
pub fn minutes(time: &str) -> Result<u32, String> {
    let number = |text: &str| text.parse::<u32>().map_err(|_| format!("not a number: {text}"));
    let (hour, minute) = time.split_once(':').ok_or_else(|| format!("there is no colon in {time}"))?;
    match (number(hour)?, number(minute)?) {
        (h @ 0..=23, m @ 0..=59) => Ok(h * 60 + m),
        _ => Err(format!("there is no time {time}")),
    }
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === accept: if let all the way
pub fn minutes(time: &str) -> Result<u32, String> {
    if let Some((hour, minute)) = time.split_once(':') {
        if let Ok(h) = hour.parse::<u32>() {
            if let Ok(m) = minute.parse::<u32>() {
                if h > 23 || m > 59 {
                    Err(format!("there is no time {time}"))
                } else {
                    Ok(h * 60 + m)
                }
            } else {
                Err(format!("not a number: {minute}"))
            }
        } else {
            Err(format!("not a number: {hour}"))
        }
    } else {
        Err(format!("there is no colon in {time}"))
    }
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === accept: unwrap after a check
pub fn minutes(time: &str) -> Result<u32, String> {
    if !time.contains(':') {
        return Err(format!("there is no colon in {time}"));
    }
    let (hour, minute) = time.split_once(':').unwrap();
    for text in [hour, minute] {
        if text.parse::<u32>().is_err() {
            return Err(format!("not a number: {text}"));
        }
    }
    let hour: u32 = hour.parse().unwrap();
    let minute: u32 = minute.parse().unwrap();
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === accept: checked_sub
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    minutes(end)?.checked_sub(start).ok_or(String::from("the end is before the start"))
}

// === accept: a string literal for ok_or
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let (start, end) = (minutes(start)?, minutes(end)?);
    let difference = end.checked_sub(start).ok_or("the end is before the start")?;
    Ok(difference)
}

// === accept: matches in duration
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    match minutes(start) {
        Err(error) => Err(error),
        Ok(a) => match minutes(end) {
            Err(error) => Err(error),
            Ok(b) => {
                if a <= b {
                    Ok(b - a)
                } else {
                    Err("the end is before the start".to_string())
                }
            }
        },
    }
}

// === accept: signed numbers
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let difference = -(minutes(start)? as i32) + minutes(end)? as i32;
    if difference < 0 {
        return Err(String::from("the end is before the start"));
    }
    Ok(difference as u32)
}

// === reject: 24:00 is a time
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 24 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: 60 minutes
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 60 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: trims the parts
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.trim().parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.trim().parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: the wrong number in the message
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: the whole time in the message
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {time}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {time}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: the last colon
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.rsplit_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: the range of the hour first
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    if hour > 23 {
        return Err(format!("there is no time {time}"));
    }
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: numbers up to 255
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u8>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u8>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour as u32 * 60 + minute as u32)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: loops over split
pub fn minutes(time: &str) -> Result<u32, String> {
    if !time.contains(':') {
        return Err(format!("there is no colon in {time}"));
    }
    let mut parts = Vec::new();
    for part in time.split(':') {
        let Ok(number) = part.parse::<u32>() else {
            return Err(format!("not a number: {part}"));
        };
        parts.push(number);
    }
    if parts[0] > 23 || parts[1] > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(parts[0] * 60 + parts[1])
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: checks the sum
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || hour * 60 + minute >= 1440 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: overnight
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Ok(end + 1440 - start);
    }
    Ok(end - start)
}

// === reject: the same time is an error
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end <= start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: reads the end first
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let end = minutes(end)?;
    let start = minutes(start)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}

// === reject: an error becomes 0
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end).unwrap_or(0);
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}
