use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 2;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance <= smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
