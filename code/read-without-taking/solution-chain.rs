pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}
