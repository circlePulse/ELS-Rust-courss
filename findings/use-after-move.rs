// === reject: names of more than 100 letters are cut off
pub fn receipt(customer: String) -> String {
    let name: String = customer.chars().take(100).collect();
    format!("*** {name} ***\nPaid by {name}")
}

// === reject: a name of more than 255 bytes is cut off, because its length is kept in a u8
pub fn receipt(customer: String) -> String {
    let length = customer.len() as u8 as usize;
    let name = if customer.len() > 255 { customer.chars().take(length).collect() } else { customer };
    format!("*** {name} ***\nPaid by {name}")
}

// === reject: remembers receipts by the length of the name
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static DONE: RefCell<HashMap<usize, String>> = RefCell::new(HashMap::new());
}

pub fn receipt(customer: String) -> String {
    DONE.with(|done| {
        done.borrow_mut()
            .entry(customer.len())
            .or_insert_with(|| format!("*** {customer} ***\nPaid by {customer}"))
            .clone()
    })
}

// === reject: from the third receipt on, a number is added
use std::cell::Cell;

thread_local! {
    static COUNT: Cell<u32> = const { Cell::new(0) };
}

pub fn receipt(customer: String) -> String {
    let count = COUNT.get() + 1;
    COUNT.set(count);
    let number = if count > 10 { format!(" ({count})") } else { String::new() };
    format!("*** {customer} ***\nPaid by {customer}{number}")
}

// === reject: a tab in the name becomes a space
pub fn receipt(customer: String) -> String {
    let customer = customer.replace('\t', " ");
    format!("*** {customer} ***\nPaid by {customer}")
}

// === reject: two spaces in a row inside the name become one
pub fn receipt(customer: String) -> String {
    let customer = customer.replace("  ", " ");
    format!("*** {customer} ***\nPaid by {customer}")
}

// === reject: curly brackets in the name are taken away
pub fn receipt(customer: String) -> String {
    let customer = customer.replace(['{', '}'], "");
    format!("*** {customer} ***\nPaid by {customer}")
}

// === reject: every name begins with a capital
pub fn receipt(customer: String) -> String {
    let mut letters = customer.chars();
    let name = match letters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + letters.as_str(),
        None => String::new(),
    };
    format!("*** {name} ***\nPaid by {name}")
}

// === reject: the name is found again by cutting the banner at its stars
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top.split("***").nth(1).unwrap_or("").to_string();
    let name = &name[1..name.len() - 1];
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
