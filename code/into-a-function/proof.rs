fn through(text: String) -> String {
    text
}

#[test]
fn moving_in_and_out_does_not_touch_the_text() {
    let word = String::from("ahoy");
    assert_eq!((word.len(), word.capacity()), (4, 4));
    let address = word.as_ptr();
    assert_eq!(through(word).as_ptr(), address);
}

#[test]
fn one_more_letter_brings_spare_room() {
    let mut louder = String::from("ahoy");
    louder.push('!');
    assert_eq!((louder.len(), louder.capacity()), (5, 8));
}
