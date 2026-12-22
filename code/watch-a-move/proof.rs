#[test]
fn a_move_does_not_touch_the_text() {
    let a = String::from("hi");
    assert_eq!((a.len(), a.capacity()), (2, 2));
    let address = a.as_ptr();
    let b = a;
    assert_eq!(b.as_ptr(), address);
    assert_eq!((b.len(), b.capacity()), (2, 2));
}

#[test]
fn growing_asks_for_eight_bytes() {
    let mut b = String::from("hi");
    b.push_str(" there");
    assert_eq!((b.len(), b.capacity()), (8, 8));
}

#[test]
fn a_number_has_a_fixed_size() {
    assert_eq!(size_of::<i32>(), 4);
}
