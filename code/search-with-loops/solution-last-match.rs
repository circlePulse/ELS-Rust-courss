pub fn largest_divisor(n: u32) -> u32 {
    let mut found = 1;
    for d in 1..n {
        if n % d == 0 {
            found = d;
        }
    }
    found
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}
