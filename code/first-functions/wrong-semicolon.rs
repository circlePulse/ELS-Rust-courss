pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b };
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
