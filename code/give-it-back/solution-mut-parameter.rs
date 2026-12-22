pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(&name);
    letter
}
