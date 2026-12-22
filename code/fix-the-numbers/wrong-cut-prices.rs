fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults * adult_price as i32 + children * child_price as i32;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}
