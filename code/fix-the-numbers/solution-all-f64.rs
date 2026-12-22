fn main() {
    let adults = 2.0;
    let children = 3.0;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}
