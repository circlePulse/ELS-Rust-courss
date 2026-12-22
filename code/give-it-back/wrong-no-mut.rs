pub fn sign(letter: String, name: String) -> String {
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}
