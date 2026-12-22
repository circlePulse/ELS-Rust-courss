fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    drop(holder);
    println!("{holder}");
}
