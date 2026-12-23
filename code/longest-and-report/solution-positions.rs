pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for i in 0..words.len() {
        text = format!("{text}{} ", words[i]);
    }
    let found = longest(&words);
    format!("{text}(longest: {found})")
}
