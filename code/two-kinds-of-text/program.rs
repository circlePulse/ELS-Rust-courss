fn main() {
    let fixed = "ahoy";
    let word = String::from("harbour");
    let part = &word[..4];
    println!("{fixed} {word} {part}");
}
