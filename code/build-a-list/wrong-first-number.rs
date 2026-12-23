pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = vec![numbers[0]];
    for i in 1..numbers.len() {
        totals.push(totals[i - 1] + numbers[i]);
    }
    totals
}

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
