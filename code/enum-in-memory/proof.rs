#[allow(dead_code)]
enum Load {
    Empty,
    Passengers(u32),
    Goods { name: String, tonnes: u32 },
}

#[test]
fn every_variant_takes_the_same_room() {
    let all = [
        Load::Empty,
        Load::Passengers(12),
        Load::Goods { name: String::from("sand"), tonnes: 3 },
    ];
    for load in &all {
        assert_eq!(size_of_val(load), size_of::<Load>());
    }
    assert!(size_of::<Load>() >= size_of::<(String, u32)>());
}

#[test]
fn the_characters_are_on_the_heap() {
    let load = Load::Goods { name: String::from("sand"), tonnes: 3 };
    let Load::Goods { name, .. } = &load else { panic!("not goods") };
    let start = &raw const load as usize;
    let characters = name.as_ptr() as usize;
    assert!(characters < start || characters >= start + size_of::<Load>());
}
