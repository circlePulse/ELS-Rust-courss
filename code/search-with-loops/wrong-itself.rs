pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..=n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}
