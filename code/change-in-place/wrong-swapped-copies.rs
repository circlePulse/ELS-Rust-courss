pub fn swap(a: &mut i32, b: &mut i32) {
    let mut first = *a;
    let mut second = *b;
    let old = first;
    first = second;
    second = old;
    println!("{first} {second}");
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}
