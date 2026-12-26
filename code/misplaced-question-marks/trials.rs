// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: split_once
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let (_, extension) = file.split_once('.')?;
    Some(extension)
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === accept: a match instead of ?
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    match file.find('.') {
        Some(dot) => Some(&file[dot + 1..]),
        None => None,
    }
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === accept: get with a range
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let start = file.find('.')? + 1;
    file.get(start..)
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === accept: a closure
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    file.find('.').map(|dot| &file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === accept: all in one line
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(prices: &mut HashMap<String, u32>, name: &str, text: &str) -> Result<(), ParseIntError> {
    prices.insert(String::from(name), text.parse()?);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === accept: a match for the price
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(prices: &mut HashMap<String, u32>, name: &str, text: &str) -> Result<(), ParseIntError> {
    match text.parse::<u32>() {
        Ok(price) => {
            prices.insert(name.to_string(), price);
            Ok(())
        }
        Err(error) => Err(error),
    }
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === accept: the full path of the error
use std::collections::HashMap;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), std::num::ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === accept: entry
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(prices: &mut HashMap<String, u32>, name: &str, text: &str) -> Result<(), ParseIntError> {
    let new = text.parse::<u32>()?;
    *prices.entry(name.to_string()).or_insert(0) = new;
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === accept: get(0) and to_string
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let crew = crews.get(boat)?;
    let first = crew.get(0)?;
    Some(first.to_string())
}

// === accept: cloned
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    crews.get(boat)?.first().cloned()
}

// === accept: if let in if let
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    if let Some(crew) = crews.get(boat) {
        if let Some(name) = crew.first() {
            return Some(name.clone());
        }
    }
    None
}

// === accept: checks before it reads
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    if !crews.contains_key(boat) || crews[boat].is_empty() {
        return None;
    }
    Some(crews[boat][0].clone())
}

// === reject: an empty extension
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.').unwrap_or(file.len() - 1);
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === reject: with the dot
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === reject: after the last dot
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.rfind('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === reject: None for an empty extension
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    if dot + 1 == file.len() {
        return None;
    }
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === reject: the name before the dot
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[..dot])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === reject: 0 for a wrong price
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>().unwrap_or(0);
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === reject: removes the old price first
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    prices.remove(name);
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === reject: keeps the old price
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.entry(name.to_string()).or_insert(price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === reject: trims the price
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.trim().parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}

// === reject: the last of the crew
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.last()?;
    Some(captain.clone())
}

// === reject: an empty name for no captain
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let crew = crews.get(boat)?;
    match crew.first() {
        Some(name) => Some(name.clone()),
        None => Some(String::new()),
    }
}

// === reject: panics for an empty crew
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    Some(crews.get(boat)?[0].clone())
}

// === reject: panics for an unknown boat
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    Some(crews[boat].first()?.clone())
}

// === accept: extension returns a String
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<String> {
    let dot = file.find('.')?;
    Some(file[dot + 1..].to_string())
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}
