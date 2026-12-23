pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for i in 0..words.len() {
        total += words[i].len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for i in 0..words.len() {
        if words[i].len() > limit {
            count += 1;
        }
    }
    count
}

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
