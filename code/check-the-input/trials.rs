// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: if let with else
pub fn read_people(text: &str) -> Result<u32, String> {
    if let Ok(people) = text.trim().parse::<u32>() {
        if people >= 1 && people <= 12 {
            Ok(people)
        } else {
            Err(format!("must be from 1 to 12, not {people}"))
        }
    } else {
        Err(format!("not a valid number: {}", text.trim()))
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
        }
    }
    sum
}

// === accept: a match with ranges
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse() {
        Ok(people @ 1..=12) => Ok(people),
        Ok(other) => Err(format!("must be from 1 to 12, not {other}")),
        Err(_) => Err("not a valid number: ".to_string() + text),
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
        }
    }
    sum
}

// === accept: map_err and a question mark
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    let people = text.parse::<u32>().map_err(|_| format!("not a valid number: {text}"))?;
    if (1..=12).contains(&people) { Ok(people) } else { Err(format!("must be from 1 to 12, not {people}")) }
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
        }
    }
    sum
}

// === accept: let else
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    let Ok(people) = text.parse::<u32>() else {
        return Err(format!("not a valid number: {text}"));
    };
    match people {
        1..=12 => Ok(people),
        _ => Err(format!("must be from 1 to 12, not {people}")),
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
        }
    }
    sum
}

// === accept: is_err and unwrap
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    let result = text.parse::<u32>();
    if result.is_err() {
        return Err(format!("not a valid number: {text}"));
    }
    let people = result.unwrap();
    if people == 0 || people > 12 {
        return Err(format!("must be from 1 to 12, not {people}"));
    }
    Ok(people)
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
        }
    }
    sum
}

// === accept: counts the characters in a loop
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
    let mut length = 0;
    let mut only_spaces = true;
    for c in name.chars() {
        length += 1;
        if !c.is_whitespace() {
            only_spaces = false;
        }
    }
    if only_spaces {
        Err("the name is missing".to_string())
    } else if length > 20 {
        Err(format!("{length} characters are too many"))
    } else {
        Ok(())
    }
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        }
    }
    sum
}

// === accept: compares with an empty string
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
    if name.trim() == "" {
        return Err("the name is missing".into());
    }
    match name.chars().count() {
        0..=20 => Ok(()),
        length => Err(format!("{length} characters are too many")),
    }
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        }
    }
    sum
}

// === accept: split_whitespace finds no word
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
    if name.split_whitespace().next().is_none() {
        return Err(String::from("the name is missing"));
    }
    if name.chars().nth(20).is_some() {
        return Err(format!("{} characters are too many", name.chars().count()));
    }
    Ok(())
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        }
    }
    sum
}

// === accept: unwrap_or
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
        sum += text.parse::<u32>().unwrap_or(0);
    }
    sum
}

// === accept: match with an empty arm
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
    for i in 0..texts.len() {
        match texts[i].parse::<u32>() {
            Ok(number) => sum += number,
            Err(_) => {}
        }
    }
    sum
}

// === accept: a chain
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
    texts.iter().filter_map(|text| text.parse::<u32>().ok()).sum()
}

// === accept: recursion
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
    if texts.is_empty() {
        return 0;
    }
    texts[0].parse::<u32>().unwrap_or(0) + add_up(&texts[1..])
}

// === reject: forgets to trim
pub fn read_people(text: &str) -> Result<u32, String> {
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
        }
    }
    sum
}

// === reject: the message has the spaces
pub fn read_people(text: &str) -> Result<u32, String> {
    match text.trim().parse::<u32>() {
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
        }
    }
    sum
}

// === reject: 12 is too many
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse::<u32>() {
        Ok(people) => {
            if people < 1 || people >= 12 {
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
        }
    }
    sum
}

// === reject: forgets 0
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse::<u32>() {
        Ok(people) => {
            if people > 12 {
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
        }
    }
    sum
}

// === reject: parses as i32
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse::<i32>() {
        Ok(people) => {
            if people < 1 || people > 12 {
                return Err(format!("must be from 1 to 12, not {people}"));
            }
            Ok(people as u32)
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
        }
    }
    sum
}

// === reject: parses as u8
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse::<u8>() {
        Ok(people) => {
            if people < 1 || people > 12 {
                return Err(format!("must be from 1 to 12, not {people}"));
            }
            Ok(people as u32)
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
        }
    }
    sum
}

// === reject: the message of the compiler's library
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse::<u32>() {
        Ok(people) => {
            if people < 1 || people > 12 {
                return Err(format!("must be from 1 to 12, not {people}"));
            }
            Ok(people)
        }
        Err(error) => Err(error.to_string()),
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
        }
    }
    sum
}

// === reject: counts bytes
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
    let length = name.len();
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
        }
    }
    sum
}

// === reject: 20 is too many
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
    if length >= 20 {
        return Err(format!("{length} characters are too many"));
    }
    Ok(())
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        }
    }
    sum
}

// === reject: a name of spaces is fine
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
    if name.is_empty() {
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
        }
    }
    sum
}

// === accept: the length before the spaces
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
    let length = name.chars().count();
    if length > 20 {
        return Err(format!("{length} characters are too many"));
    }
    if name.trim().is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        }
    }
    sum
}

// === reject: stops at the first text that is wrong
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

// === reject: trims in add_up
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
        if let Ok(number) = text.trim().parse::<u32>() {
            sum += number;
        }
    }
    sum
}

// === reject: counts instead of adding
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
            sum += number.min(1);
        }
    }
    sum
}

// === reject: negative numbers count too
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
        if let Ok(number) = text.parse::<i32>() {
            sum += number.unsigned_abs();
        }
    }
    sum
}

// === reject: counts without the spaces at both ends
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
    let name = name.trim();
    if name.is_empty() {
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
        }
    }
    sum
}
