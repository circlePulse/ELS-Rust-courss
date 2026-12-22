#[test]
fn a_full_list_needs_a_larger_block() {
    let mut depths = vec![4, 7];
    assert_eq!((depths.len(), depths.capacity()), (2, 2));
    depths.push(9);
    assert_eq!((depths.len(), depths.capacity()), (3, 4));
}
