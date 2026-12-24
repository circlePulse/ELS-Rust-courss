fn raise(level: &mut i32, by: i32) {
    *level += by;
}
fn main() {
    let mut tide = 3;
    raise(&mut tide, 2);
    println!("{tide}");
}
