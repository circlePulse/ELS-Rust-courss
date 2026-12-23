const SEATS: i32 = 50;

fn empty_seats(passengers: [i32; 5]) -> [i32; 5] {
    let mut empty = [0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    empty
}

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    for number in passengers {
        if number >= 30 {
            busy += 1;
        }
    }
    (busy, 5 - busy)
}

fn average(passengers: [i32; 5]) -> f64 {
    let mut sum = 0;
    for number in passengers {
        sum += number;
    }
    sum as f64 / 5.0
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    let (busy, quiet) = busy_and_quiet(passengers);
    println!("Passengers: {passengers:?}");
    println!("Empty seats: {:?}", empty_seats(passengers));
    println!("{busy} busy trips, {quiet} quiet trips");
    println!("Average: {}", average(passengers));
}
