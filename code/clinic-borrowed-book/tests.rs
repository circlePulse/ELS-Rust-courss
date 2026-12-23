use exercise::{announce, hand_out};

fn texts(titles: &[&str]) -> Vec<String> {
    titles.iter().map(|title| title.to_string()).collect()
}

const ODD: [&str; 12] = ["", "Dune", " ", " edges ", "Dune", "two\nlines", "{title}", r"C:\new", "a\0b", "L'Étranger", "Emma.", "名前"];

#[test]
fn announce_names_the_book() {
    let shelf = texts(&["Emma", "Dune"]);
    assert_eq!(announce(&shelf, 1), "Today we read Dune.", "announce for [\"Emma\", \"Dune\"] and position 1");
    assert_eq!(announce(&shelf, 0), "Today we read Emma.", "announce for [\"Emma\", \"Dune\"] and position 0");
}

#[test]
fn announce_works_for_every_title() {
    let shelf = texts(&ODD);
    for place in 0..ODD.len() {
        let title = ODD[place];
        assert_eq!(announce(&shelf, place), format!("Today we read {title}."), "announce for the title {title:?}");
    }
}

#[test]
fn hand_out_gives_the_book() {
    assert_eq!(hand_out(&mut texts(&["Emma", "Dune", "Nana"]), 0), "Emma", "the result of hand_out for [\"Emma\", \"Dune\", \"Nana\"] and position 0");
    assert_eq!(hand_out(&mut texts(&["Emma", "Dune", "Nana"]), 2), "Nana", "the result of hand_out for [\"Emma\", \"Dune\", \"Nana\"] and position 2");
}

#[test]
fn hand_out_takes_the_book_off_the_shelf() {
    for (place, left) in [(0, ["Dune", "Nana"]), (1, ["Emma", "Nana"]), (2, ["Emma", "Dune"])] {
        let mut shelf = texts(&["Emma", "Dune", "Nana"]);
        hand_out(&mut shelf, place);
        assert_eq!(shelf, left, "[\"Emma\", \"Dune\", \"Nana\"] after hand_out with position {place}");
    }
}

#[test]
fn hand_out_works_for_every_title() {
    for place in 0..ODD.len() {
        let mut shelf = texts(&ODD);
        let mut left = shelf.clone();
        left.remove(place);
        assert_eq!(hand_out(&mut shelf, place), ODD[place], "the result of hand_out for {ODD:?} and position {place}");
        assert_eq!(shelf, left, "{ODD:?} after hand_out with position {place}");
    }
}

#[test]
fn both_work_for_every_size() {
    for size in [1usize, 2, 3, 4, 5, 10, 99, 100, 101, 127, 128, 255, 256, 257, 500, 999, 1000] {
        for place in [0, 1, size / 2, size.saturating_sub(2), size - 1] {
            let place = place.min(size - 1);
            let mut shelf: Vec<String> = (0..size).map(|n| format!("Book {n}")).collect();
            let mut left = shelf.clone();
            left.remove(place);
            assert_eq!(announce(&shelf, place), format!("Today we read Book {place}."), "announce for {size} books and position {place}");
            assert_eq!(hand_out(&mut shelf, place), format!("Book {place}"), "the result of hand_out for {size} books and position {place}");
            assert!(shelf == left, "A shelf of {size} books is wrong after hand_out with position {place}. It has {} books now. Only this one should be missing, and the others should be in the same order.", shelf.len());
        }
    }
}

#[test]
fn the_shelf_can_be_emptied() {
    let mut shelf: Vec<String> = Vec::with_capacity(500);
    shelf.extend((0..300).map(|n| format!("Book {n}")));
    for n in 0..300 {
        assert_eq!(hand_out(&mut shelf, 0), format!("Book {n}"), "the result of hand_out number {n}, always with position 0");
    }
    assert!(shelf.is_empty(), "After 300 of 300 books were handed out, the shelf still has {} books.", shelf.len());
}
