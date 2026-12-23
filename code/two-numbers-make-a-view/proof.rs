#[test]
fn a_slice_is_a_pointer_and_a_length() {
    assert_eq!(size_of::<&[i32]>(), 16);
    assert_eq!(size_of::<&Vec<i32>>(), 8);
}

#[test]
fn a_slice_points_into_the_vector() {
    let depths = vec![4, 7, 9, 12];
    let middle = &depths[1..3];
    assert!(std::ptr::eq(&middle[0], &depths[1]));
    assert_eq!(depths.capacity(), 4);
}
