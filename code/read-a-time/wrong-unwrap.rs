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
    let start = minutes(start).unwrap();
    let end = minutes(end).unwrap();
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}
