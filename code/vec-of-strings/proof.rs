#[test]
fn the_characters_stay_where_they_are() {
    let mut boats = vec![String::from("Alma"), String::from("Bo")];
    assert_eq!((boats.len(), boats.capacity()), (2, 2));
    let (alma, bo) = (boats[0].as_ptr(), boats[1].as_ptr());
    boats.push(String::from("Cleo"));
    assert_eq!((boats.len(), boats.capacity()), (3, 4));
    assert_eq!((boats[0].as_ptr(), boats[1].as_ptr()), (alma, bo));
}

#[test]
fn an_element_is_a_pointer_a_length_and_a_capacity() {
    assert_eq!(size_of::<String>(), 3 * size_of::<usize>());
}
