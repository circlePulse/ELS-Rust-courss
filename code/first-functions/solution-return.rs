pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        return 5;
    }
    if weight <= 10 {
        return 9;
    }
    9 + (weight - 10)
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 400 == 0 {
        return true;
    }
    if year % 100 == 0 {
        return false;
    }
    year % 4 == 0
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}
