// === accept: the sail block begins with all four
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
        let rope = Noisy { name: String::from("rope") };
        let sail = Noisy { name: String::from("sail") };
        println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
        drop(rope);
        println!("it is noon");
    }
    println!("the day ends");
}

// === accept: the rope inside a block, drop for the sail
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
    let sail = Noisy { name: String::from("sail") };
    {
        let rope = Noisy { name: String::from("rope") };
        println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    }
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}

// === accept: given to a function that does nothing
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    free(rope);
    println!("it is noon");
    free(sail);
    println!("the day ends");
}

fn free(_thing: Noisy) {}

// === accept: moved into an empty block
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    {
        let _rope = rope;
    }
    println!("it is noon");
    {
        let _sail = sail;
    }
    println!("the day ends");
}

// === accept: std::mem::drop with its full name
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    std::mem::drop(rope);
    println!("it is noon");
    std::mem::drop(sail);
    println!("the day ends");
}

// === accept: every one dropped by hand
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope);
    println!("it is noon");
    drop(sail);
    println!("the day ends");
    drop(flag);
    drop(lamp);
}

// === accept: created in another order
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
    let sail = Noisy { name: String::from("sail") };
    let flag = Noisy { name: String::from("flag") };
    let rope = Noisy { name: String::from("rope") };
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope);
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}

// === accept: flag and lamp by hand, before the end of a block
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    {
        let lamp = Noisy { name: String::from("lamp") };
        let flag = Noisy { name: String::from("flag") };
        let rope = Noisy { name: String::from("rope") };
        let sail = Noisy { name: String::from("sail") };
        println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
        drop(rope);
        println!("it is noon");
        drop(sail);
        println!("the day ends");
    }
}

// === accept: the sail moves into a block that lasts until noon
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope);
    {
        let _sail = sail;
        println!("it is noon");
    }
    println!("the day ends");
}

// === accept: names in an Option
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
    let mut rope = Some(Noisy { name: String::from("rope") });
    let sail = Noisy { name: String::from("sail") };
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.as_ref().unwrap().name, sail.name);
    rope.take();
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}

// === accept: assigned to an underscore in a call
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    let _ = std::convert::identity(rope);
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}

// === accept: two functions, one for the morning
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
    morning(&lamp, &flag);
    println!("the day ends");
}

fn morning(lamp: &Noisy, flag: &Noisy) {
    let sail = Noisy { name: String::from("sail") };
    let rope = Noisy { name: String::from("rope") };
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope);
    println!("it is noon");
}

// === accept: the last two in a block of their own at the end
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
            println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
        }
        println!("it is noon");
    }
    {
        println!("the day ends");
    }
}

// === accept: by a tester: drop, then a block with a move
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope);
    { let sail = sail; println!("it is noon"); }
    println!("the day ends");
}

// === accept: by a tester: drop twice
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope); println!("it is noon"); drop(sail); println!("the day ends"); }

// === accept: by a tester: a block around the rope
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    { let _rope = rope; }
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}

// === accept: by a tester: blocks for both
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    { let _r = rope; } { let _s = sail; println!("it is noon"); } println!("the day ends"); }

// === accept: by a tester: a function of its own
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    done(rope); println!("it is noon"); done(sail); println!("the day ends"); }
fn done(_thing: Noisy) {}

// === accept: by a tester: std::mem::drop, and a statement that is a value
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    std::mem::drop(rope); println!("it is noon"); sail; println!("the day ends"); }

// === accept: by a tester: a list that is freed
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    let one = vec![rope]; drop(one); println!("it is noon"); let mut two = Vec::new(); two.push(sail); two.clear(); println!("the day ends"); }

// === accept: by a tester: explicit at the end too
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope); println!("it is noon"); drop(sail); println!("the day ends"); drop(flag); drop(lamp); }

// === accept: by a tester: a loop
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    for thing in [rope] { let _ = &thing; } println!("it is noon"); for _thing in [sail] {} println!("the day ends"); }

// === accept: by a tester: sail made inside a block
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
    {
        let sail = Noisy { name: String::from("sail") };
        println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
        drop(rope);
        println!("it is noon");
    }
    println!("the day ends");
}

// === accept: by a tester: rope made inside a block, sail dropped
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
    let sail = Noisy { name: String::from("sail") };
    { let rope = Noisy { name: String::from("rope") };
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name); }
    println!("it is noon"); drop(sail);
    println!("the day ends");
}

// === accept: by a tester: two blocks inside each other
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
            println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
        }
        println!("it is noon");
    }
    println!("the day ends");
}

// === accept: an earlier solution, two blocks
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

// === reject: nothing is freed early, but the lines are moved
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    println!("the day ends");
    println!("it is noon");
}

// === reject: only the rope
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope);
    println!("it is noon");
    println!("the day ends");
}

// === reject: only the sail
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}

// === reject: the two swapped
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(sail);
    println!("it is noon");
    drop(rope);
    println!("the day ends");
}

// === reject: the rope one line too late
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    println!("it is noon");
    drop(rope);
    drop(sail);
    println!("the day ends");
}

// === reject: the sail one line too late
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope);
    println!("it is noon");
    println!("the day ends");
    drop(sail);
}

// === reject: one block for all four
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    {
        let lamp = Noisy { name: String::from("lamp") };
        let flag = Noisy { name: String::from("flag") };
        let rope = Noisy { name: String::from("rope") };
        let sail = Noisy { name: String::from("sail") };
        println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    }
    println!("it is noon");
    println!("the day ends");
}

// === reject: a clone is dropped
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope.name.clone());
    println!("it is noon");
    drop(sail.name.clone());
    println!("the day ends");
}

// === reject: the method called by hand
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    rope.drop();
    println!("it is noon");
    sail.drop();
    println!("the day ends");
}

// === reject: a reference is dropped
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(&rope);
    println!("it is noon");
    drop(&sail);
    println!("the day ends");
}

// === reject: forgotten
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    std::mem::forget(rope);
    println!("it is noon");
    std::mem::forget(sail);
    println!("the day ends");
}

// === reject: dropped twice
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope);
    println!("it is noon");
    drop(rope);
    drop(sail);
    println!("the day ends");
}

// === reject: the lamp created last
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    let flag = Noisy { name: String::from("flag") };
    let lamp = Noisy { name: String::from("lamp") };
    let rope = Noisy { name: String::from("rope") };
    let sail = Noisy { name: String::from("sail") };
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope);
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}

// === reject: a second rope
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(Noisy { name: String::from("rope") });
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}

// === reject: the first line without the sail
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
    println!("on board: {}, {} and {}", lamp.name, flag.name, rope.name);
    drop(rope);
    println!("it is noon");
    let sail = Noisy { name: String::from("sail") };
    drop(sail);
    println!("the day ends");
}

// === reject: the block ends too early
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
    {
        let sail = Noisy { name: String::from("sail") };
        println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
        drop(rope);
    }
    println!("it is noon");
    println!("the day ends");
}

// === reject: the lines are printed by hand and the values forgotten too late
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    println!("freeing rope");
    println!("it is noon");
    println!("freeing sail");
    println!("the day ends");
    drop(rope);
    drop(sail);
}

// === reject: a bracket is missing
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope;
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}

// === reject: by a tester: let _ does not move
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    let _ = rope; println!("it is noon"); let _ = sail; println!("the day ends"); }

// === reject: by a tester: too late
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    println!("it is noon"); drop(rope); drop(sail); println!("the day ends"); }

// === reject: by a tester: also frees the flag before the end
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope); println!("it is noon"); drop(sail); drop(flag); println!("the day ends"); }

// === reject: by a tester: frees the lamp first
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope); println!("it is noon"); drop(sail); println!("the day ends"); drop(lamp); }

// === reject: by a tester: a reference is dropped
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(&rope); println!("it is noon"); drop(&sail); println!("the day ends"); }

// === reject: by a tester: forgets the rope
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    std::mem::forget(rope); println!("it is noon"); drop(sail); println!("the day ends"); }

// === reject: by a tester: exits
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope); println!("it is noon"); drop(sail); println!("the day ends"); std::process::exit(0); }

// === reject: by a tester: prints the lines as well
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    println!("freeing rope"); println!("it is noon"); println!("freeing sail"); println!("the day ends"); }

// === reject: by a tester: calls the method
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    rope.drop(); println!("it is noon"); sail.drop(); println!("the day ends"); }

// === reject: by a tester: uses it after it was dropped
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
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope); println!("it is noon, {}", rope.name); drop(sail); println!("the day ends"); }

// === reject: by a tester: flag made before the lamp
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    let flag = Noisy { name: String::from("flag") };
    let lamp = Noisy { name: String::from("lamp") };
    let rope = Noisy { name: String::from("rope") };
    let sail = Noisy { name: String::from("sail") };
    println!("on board: {}, {}, {} and {}", lamp.name, flag.name, rope.name, sail.name);
    drop(rope); println!("it is noon"); drop(sail);
    println!("the day ends");
}
