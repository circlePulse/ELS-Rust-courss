struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    let lamp = Noisy { name: String::from("lamp") };
    let flag = Noisy { name: String::from("flag") };
    let rope = Noisy { name: String::from("rope") };
    let sail = Noisy { name: String::from("sail") };
    println!(
        "on board: {}, {}, {} and {}",
        lamp.name, flag.name, rope.name, sail.name
    );
    println!("freeing rope");
    println!("it is noon");
    println!("freeing sail");
    println!("the day ends");
}
