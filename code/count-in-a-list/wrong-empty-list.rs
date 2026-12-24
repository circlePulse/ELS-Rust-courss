pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts: Vec<i32> = Vec::new();
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
