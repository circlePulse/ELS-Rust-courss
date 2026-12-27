/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
