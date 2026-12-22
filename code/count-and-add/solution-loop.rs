pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    loop {
        if current == 1 {
            break steps;
        }
        current = if current % 2 == 0 { current / 2 } else { current * 3 + 1 };
        steps += 1;
    }
}
