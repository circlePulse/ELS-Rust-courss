#[test]
fn a_string_made_from_a_text_has_no_spare_room() {
    let word = String::from("tide");
    assert_eq!((word.len(), word.capacity()), (4, 4));
    let port = String::from("Rotterdam");
    assert_eq!((port.len(), port.capacity()), (9, 9));
}

#[test]
fn every_string_takes_24_bytes_on_the_stack() {
    assert_eq!(size_of::<String>(), 24);
    assert_eq!(size_of::<String>(), 3 * size_of::<usize>());
}
