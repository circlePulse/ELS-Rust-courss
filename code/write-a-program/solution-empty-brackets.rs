fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {} carries {} crates.", boat, crates);
    println!("Each crate weighs {} kilos.", weight);
    println!("Together that is {} kilos.", crates * weight);
}
