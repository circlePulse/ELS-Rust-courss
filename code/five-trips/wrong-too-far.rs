const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if number >= 30 {
            busy += 1;
        } else {
            quiet += 1;
        }
    }
    (busy, quiet)
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..=5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}
