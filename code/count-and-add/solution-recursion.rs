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

fn divisor_from(n: u32, d: u32) -> u32 {
    if n % d == 0 { d } else { divisor_from(n, d - 1) }
}

pub fn largest_divisor(n: u32) -> u32 {
    divisor_from(n, n - 1)
}

fn departure_from(time: u32, a: u32, b: u32) -> u32 {
    if time % b == 0 { time } else { departure_from(time + a, a, b) }
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    departure_from(a, a, b)
}
