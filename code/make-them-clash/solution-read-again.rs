fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    println!("The first is still {first}");
}
