fn main() {
    let mut depths = vec![4, 7];
    depths.push(9);
    let first = &depths[0];
    let again = &depths[0];
    println!("The first is {first} and {again}");
    println!("All of them: {depths:?}");
}
