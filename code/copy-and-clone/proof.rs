#[test]
fn a_clone_is_a_separate_text() {
    let a = String::from("hi");
    let b = a.clone();
    assert_ne!(a.as_ptr(), b.as_ptr());
    assert_eq!((b.len(), b.capacity()), (2, 2));
}
