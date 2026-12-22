fn size(text: &String) -> (usize, usize) {
    (text.len(), text.as_ptr() as usize)
}

#[test]
fn a_reference_is_one_address() {
    assert_eq!(size_of::<&String>(), size_of::<usize>());
}

#[test]
fn lending_does_not_touch_the_text() {
    let word = String::from("hey");
    let address = word.as_ptr() as usize;
    assert_eq!(size(&word), (3, address));
    assert_eq!((word.as_ptr() as usize, word.len(), word.capacity()), (address, 3, 3));
}
