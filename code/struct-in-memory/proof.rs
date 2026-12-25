#[allow(dead_code)]
struct Boat {
    name: String,
    seats: u32,
}

#[test]
fn a_boat_is_as_large_as_its_fields_with_padding() {
    assert_eq!(size_of::<Boat>(), 32);
    assert_eq!(size_of::<String>() + size_of::<u32>(), 28);
}

#[test]
fn a_move_does_not_copy_the_characters() {
    let boat = Boat { name: String::from("Alma"), seats: 4 };
    let before = boat.name.as_ptr();
    let sold = boat;
    assert_eq!(sold.name.as_ptr(), before);
}
