pub fn parking_fee(minutes: u32) -> u32 {
    if minutes <= 30 {
        return 0;
    }
    let mut hours = 1;
    while hours * 60 < minutes {
        hours += 1;
    }
    let price = hours * 3;
    if price > 20 { 20 } else { price }
}
