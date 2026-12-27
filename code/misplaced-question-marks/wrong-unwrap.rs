use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.').unwrap();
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
