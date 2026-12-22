mod track;

#[test]
fn each_text_is_freed_where_its_owner_goes_out_of_scope() {
    let sea;
    {
        let outer = String::from("sea");
        assert_eq!((outer.len(), outer.capacity()), (3, 3));
        sea = track::follow(&outer);
        let sky;
        {
            let inner = String::from("sky");
            assert_eq!((inner.len(), inner.capacity()), (3, 3));
            sky = track::follow(&inner);
            assert!(!sky.is_freed());
        }
        assert!(sky.is_freed() && !sea.is_freed());
    }
    assert!(sea.is_freed());
}
