use strsim::osa_distance;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = osa_distance(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
