pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse::<u32>() {
        Ok(people) => {
            if people < 1 || people > 12 {
                return Err(format!("must be from 1 to 12, not {people}"));
            }
            Ok(people)
        }
        Err(_) => Err(format!("not a valid number: {text}")),
    }
}

pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err(String::from("the name is missing"));
    }
    let length = name.chars().count();
    if length > 20 {
        return Err(format!("{length} characters are too many"));
    }
    Ok(())
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        } else {
            break;
        }
    }
    sum
}
