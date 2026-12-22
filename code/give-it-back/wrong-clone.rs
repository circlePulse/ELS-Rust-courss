pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter.clone();
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}
