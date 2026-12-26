use std::collections::HashMap;

pub fn extension(file: &str) -> &str {
    let dot = file.find('.')?;
    &file[dot + 1..]
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
}

// Write captain here.
