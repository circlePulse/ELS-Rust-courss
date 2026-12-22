#[test]
fn a_move_hands_over_the_same_text() {
    let a = String::from("hi");
    let address = a.as_ptr();
    let b = a;
    assert_eq!(b.as_ptr(), address);
    assert_eq!((b.len(), b.capacity()), (2, 2));
}
