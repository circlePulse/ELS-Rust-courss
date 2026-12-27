use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    for command in commands {
        if levenshtein(word, command) <= 2 {
            return Some(command.to_string());
        }
    }
    None
}
