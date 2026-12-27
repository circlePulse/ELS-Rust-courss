struct Car {
    seats: u32,
}

fn main() {
    let car = Box::new(Car { seats: 4 });
    println!("{}", car.seats);
}
