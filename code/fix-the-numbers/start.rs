fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}
