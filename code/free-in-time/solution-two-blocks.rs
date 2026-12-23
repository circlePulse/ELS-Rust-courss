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
    {
        let sail = Noisy { name: String::from("sail") };
        {
            let rope = Noisy { name: String::from("rope") };
            println!(
                "on board: {}, {}, {} and {}",
                lamp.name, flag.name, rope.name, sail.name
            );
        }
        println!("it is noon");
    }
    println!("the day ends");
}
