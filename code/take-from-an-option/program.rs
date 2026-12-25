fn main() {
    let mut boat = Some(String::from("Alma"));
    let left = boat.take();
    println!("{left:?} {boat:?}");
}
