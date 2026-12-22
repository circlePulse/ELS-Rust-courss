fn main() {
    let mut depths = vec![4, 7];
    let first = &mut depths[0];
    println!("All of them: {depths:?}");
    *first = 5;
}
