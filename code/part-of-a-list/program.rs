fn main() {
    let depths = vec![4, 7, 9, 12];
    let middle = &depths[1..3];
    let rest = &depths[2..];
    println!("{middle:?} {rest:?}");
}
