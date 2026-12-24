fn main() {
    let word = String::from("Zoë");
    let start = &word[..2];
    let last = &word[2..];
    println!("{word} {start} {last}");
}
