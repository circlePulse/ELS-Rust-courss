pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; decks.len()];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
