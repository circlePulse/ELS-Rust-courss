pub fn swap(a: &mut i32, b: &mut i32) {
    *a = *b;
    *b = *a;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}
