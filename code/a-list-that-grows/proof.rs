#[test]
fn a_full_list_moves_to_a_block_twice_as_large() {
    let mut depths = vec![4, 7];
    assert_eq!((depths.len(), depths.capacity()), (2, 2));
    depths.push(9);
    assert_eq!((depths.len(), depths.capacity()), (3, 4));
}

#[test]
fn a_million_values_need_about_twenty_blocks() {
    let mut list: Vec<i32> = Vec::new();
    let mut blocks = 0;
    let mut room = 0;
    for n in 0..1_000_000 {
        list.push(n);
        if list.capacity() != room {
            room = list.capacity();
            blocks += 1;
        }
    }
    assert!((18..=21).contains(&blocks), "{blocks}");
}
