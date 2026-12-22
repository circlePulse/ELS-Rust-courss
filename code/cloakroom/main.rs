use cloakroom::{hand_back, hand_in, inventory};

fn main() {
    let room = Vec::new();
    let room = hand_in(room, String::from("red scarf"));
    let room = hand_in(room, String::from("black coat"));
    let room = hand_in(room, String::from("grey hat"));
    println!("In the room: {room:?}");

    let (room, list) = inventory(room);
    let (room, coat) = hand_back(room, 1);
    println!("Handed back: {coat}");
    println!("Still in the room: {room:?}");
    println!("The office list still says: {list:?}");
}
