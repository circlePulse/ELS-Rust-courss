pub fn parking_fee(minutes: u32) -> u32 {
    if minutes > 24 * 60 {
        panic!("{minutes} minutes are more than a day");
    }
    if minutes <= 30 {
        return 0;
    }
    let mut price = minutes / 60 * 3;
    if minutes % 60 > 0 {
        price += 3;
    }
    if price > 20 {
        price = 20;
    }
    price
}
