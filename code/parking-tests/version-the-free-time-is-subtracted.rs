pub fn parking_fee(minutes: u32) -> u32 {
    assert!(minutes <= 1440, "a day has only 1440 minutes");
    if minutes <= 30 {
        return 0;
    }
    let minutes = minutes - 30;
    let mut hours = 1;
    while hours * 60 < minutes {
        hours += 1;
    }
    let price = hours * 3;
    if price > 20 { 20 } else { price }
}
