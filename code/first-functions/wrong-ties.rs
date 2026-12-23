pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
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
