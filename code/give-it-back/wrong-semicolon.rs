pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    signed;
}
