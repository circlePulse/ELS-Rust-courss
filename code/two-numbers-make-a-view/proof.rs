#[test]
fn a_slice_is_an_address_and_a_length() {
    assert_eq!(size_of::<&[i32]>(), 16);
    assert_eq!(size_of::<&str>(), 16);
    assert_eq!(size_of::<&Vec<i32>>(), 8);
}

#[test]
fn a_slice_leads_into_the_list() {
    let depths = vec![4, 7, 9, 12];
    let middle = &depths[1..3];
    assert!(std::ptr::eq(&middle[0], &depths[1]));
    assert_eq!(depths.capacity(), 4);
}

#[test]
fn a_slice_of_a_text_leads_into_the_text() {
    let city = String::from("New York");
    assert!(std::ptr::eq(city[4..].as_ptr(), &city.as_bytes()[4]));
    assert_eq!(city.capacity(), 8);
}
