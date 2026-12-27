pub fn parking_fee(minutes: u32) -> u32 {
    if minutes > 24 * 60 {
        panic!("{minutes} minutes are more than a day");
    }
    if minutes <= 30 {
        return 0;
    }
    let mut price = 0;
    let mut paid = 0;
    while paid < minutes {
        price += 3;
        paid += 60;
    }
    if price > 20 {
        price = 20;
    }
    price
}
