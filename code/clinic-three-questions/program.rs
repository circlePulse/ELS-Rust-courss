fn main() {
    let ship = String::from("Vega");
    {
        let sign = &ship;
        println!("{sign}");
    }
    let copy = ship.clone();
    let gone = ship;
    println!("{copy} {gone}");
}
