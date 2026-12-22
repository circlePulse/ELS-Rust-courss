use cloakroom::inventory;

#[test]
fn both_lists_name_every_coat() {
    let room = vec![String::from("red scarf"), String::from("black coat")];
    let (room, list) = inventory(room);
    assert_eq!(room, ["red scarf", "black coat"], "the room after inventory([\"red scarf\", \"black coat\"])");
    assert_eq!(list, ["red scarf", "black coat"], "the list from inventory([\"red scarf\", \"black coat\"])");
}

#[test]
fn an_empty_room_gives_an_empty_list() {
    let (room, list) = inventory(vec![]);
    assert_eq!((room.len(), list.len()), (0, 0), "the lengths after inventory([])");
}

#[test]
fn the_room_keeps_the_original_coats() {
    let room = vec![String::from("red scarf"), String::from("black coat")];
    let addresses: Vec<_> = room.iter().map(|c| c.as_ptr()).collect();
    let (room, _list) = inventory(room);
    let after: Vec<_> = room.iter().map(|c| c.as_ptr()).collect();
    assert!(after == addresses, "The room now holds copies, and the originals went somewhere else. Return the original room first and the copy second.");
}
