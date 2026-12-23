const SEATS: i32 = 50;

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    let mut empty = [0; 5];
    let mut busy = 0;
    let mut quiet = 0;
    let mut average = 0;
    for i in 0..passengers.len() {
        empty[i] = SEATS - passengers[i];
        average += passengers[i];
        if passengers[i] >= 30 {
            busy += 1;
        } else {
            quiet += 1;
        }
    }
    let average: f64 = average as f64 / passengers.len() as f64;
    println!("Passengers: {passengers:?}");
    println!("Empty seats: {empty:?}");
    println!("{busy} busy trips, {quiet} quiet trips");
    println!("Average: {average}");
}
