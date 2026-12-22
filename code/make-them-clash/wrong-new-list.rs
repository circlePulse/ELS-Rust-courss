fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths = vec![9];
    println!("The first is {first}");
    println!("All of them: {depths:?}");
}
