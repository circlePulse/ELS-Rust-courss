pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let hour = hour.parse::<u32>()?;
    let minute = minute.parse::<u32>()?;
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
