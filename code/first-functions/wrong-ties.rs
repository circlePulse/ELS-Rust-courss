pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a > b && a > c {
        a
    } else if b > a && b > c {
        b
    } else {
        c
    }
}
