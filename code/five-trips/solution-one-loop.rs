const SEATS: i32 = 50;

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    let mut empty = [0; 5];
    let mut trips = (0, 0);
    let mut average = 0;
    for i in 0..passengers.len() {
        empty[i] = SEATS - passengers[i];
        average += passengers[i];
        if passengers[i] >= 30 {
            trips.0 += 1;
        } else {
            trips.1 += 1;
        }
    }
    let average: f64 = average as f64 / passengers.len() as f64;
    println!("Passengers: {passengers:?}");
    println!("Empty seats: {empty:?}");
    println!("{} busy trips, {} quiet trips", trips.0, trips.1);
    println!("Average: {average}");
}
