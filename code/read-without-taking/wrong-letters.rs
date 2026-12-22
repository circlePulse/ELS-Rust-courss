pub fn same_length(a: &String, b: &String) -> bool {
    a.chars().count() == b.chars().count()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.chars().count();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.chars().count() > limit {
            count += 1;
        }
    }
    count
}
