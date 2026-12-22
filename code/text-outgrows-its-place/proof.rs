#[test]
fn the_block_doubles_when_it_is_full() {
    let mut word = String::from("tide");
    assert_eq!((word.len(), word.capacity()), (4, 4));
    word.push('s');
    assert_eq!((word.len(), word.capacity()), (5, 8));
    let before = word.as_ptr();
    word.push_str(" in");
    assert_eq!((word.len(), word.capacity()), (8, 8));
    assert_eq!(word.as_ptr(), before);
    word.push('!');
    assert_eq!((word.len(), word.capacity()), (9, 16));
}
