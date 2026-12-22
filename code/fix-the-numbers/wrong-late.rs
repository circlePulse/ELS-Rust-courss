fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", (total as i32 / people) as f64);
}
