fn measure(text: &String) -> usize {
    text.len()
}
fn main() {
    let word = String::from("hey");
    let bytes = measure(&word);
    println!("{word} {bytes}");
}
