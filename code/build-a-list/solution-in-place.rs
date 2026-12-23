pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![of; count];
    for i in 1..count {
        list[i] = list[i - 1] + of;
    }
    list
}

pub fn running_total(mut numbers: Vec<i32>) -> Vec<i32> {
    for i in 1..numbers.len() {
        numbers[i] += numbers[i - 1];
    }
    numbers
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
