fn greet() {
    let owner = String::from("tide");
    let text = owner.leak().as_mut_ptr();
    println!("{}", text.is_null());
}
fn main() {
    greet();
    greet();
}
