fn main() {
    let mut depths = vec![4, 7];
    let first = &mut depths[0];
    depths.push(9);
    *first = 5;
    println!("All of them: {depths:?}");
}
