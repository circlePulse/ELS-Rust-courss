fn main() {
    let kept;
    {
        let word = String::from("hey");
        kept = &raw const word;
        println!("{word}");
    }
    println!("{}", kept.is_null());
}
