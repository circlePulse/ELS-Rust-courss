pub fn swap(a: &mut i32, b: &mut i32) {
    let mut first = *a;
    let mut second = *b;
    let old = first;
    first = second;
    second = old;
    println!("{first} {second}");
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}
