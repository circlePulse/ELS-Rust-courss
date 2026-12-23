pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut lowest = 0;
    let mut middle = 0;
    let mut top = 0;
    for deck in decks {
        if deck == 0 {
            lowest += 1;
        } else if deck == 1 {
            middle += 1;
        } else {
            top += 1;
        }
    }
    vec![lowest, middle, top]
}
