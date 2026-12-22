pub fn digit_sum(n: u32) -> u32 {
    if n == 0 { 0 } else { n % 10 + digit_sum(n / 10) }
}

pub fn steps_to_one(n: u32) -> u32 {
    if n == 1 {
        0
    } else if n % 2 == 0 {
        1 + steps_to_one(n / 2)
    } else {
        1 + steps_to_one(n * 3 + 1)
    }
}
