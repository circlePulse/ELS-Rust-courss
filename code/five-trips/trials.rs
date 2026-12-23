// === accept: usize for the numbers
const SEATS: usize = 50;

fn busy_and_quiet(passengers: [usize; 5]) -> (usize, usize) {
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
    for i in 0..5 {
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

// === accept: u32 and a named constant for the length
const SEATS: u32 = 50;
const TRIPS: usize = 5;

fn busy_and_quiet(passengers: [u32; TRIPS]) -> (i32, i32) {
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

    let mut empty = [0; TRIPS];
    for i in 0..TRIPS {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / TRIPS as f64;
    println!("Average: {average}");
}

// === accept: u8 is large enough
const SEATS: u8 = 50;

fn busy_and_quiet(passengers: [u8; 5]) -> (u8, u8) {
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
    for i in 0..5 {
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

// === accept: no trailing type but a suffix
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average = f64::from(average) / 5.0;
    println!("Average: {average}");
}

// === accept: a while loop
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
    let mut i = 0;
    while i < 5 {
        empty[i] = SEATS - passengers[i];
        i += 1;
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

// === accept: empty seats by map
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

    let empty = passengers.map(|number| SEATS - number);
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

// === accept: sum and filter from the library
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (usize, usize) {
    let busy = passengers.iter().filter(|number| **number >= 30).count();
    (busy, passengers.len() - busy)
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let average = passengers.iter().sum::<i32>();
    let average: f64 = average as f64 / passengers.len() as f64;
    println!("Average: {average}");
}

// === accept: a reference as the parameter
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: &[i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if *number >= 30 {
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(&passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}

// === accept: a slice as the parameter
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: &[i32]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if *number >= 30 {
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(&passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}

// === accept: a Vec instead of an array
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: &Vec<i32>) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if *number >= 30 {
            busy += 1;
        } else {
            quiet += 1;
        }
    }
    (busy, quiet)
}

fn main() {
    let passengers = vec![31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = vec![0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(&passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in &passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}

// === accept: the tuple is not taken apart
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let trips = busy_and_quiet(passengers);
    println!("{} busy trips, {} quiet trips", trips.0, trips.1);

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}

// === accept: more than 29 instead of 30 or more
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if number > 29 {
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
    for i in 0..5 {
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

// === accept: the empty seats counted from a full boat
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

    let mut empty = [SEATS; 5];
    for i in 0..5 {
        empty[i] -= passengers[i];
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

// === accept: the brackets with the value after the text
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
    println!("Passengers: {:?}", passengers);

    let mut empty = [0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {:?}", empty);

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}

// === accept: the average with one decimal place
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
    for i in 0..5 {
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
    println!("Average: {average:.1}");
}

// === accept: f32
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f32 = average as f32 / 5.0;
    println!("Average: {average}");
}

// === accept: the constant inside main
fn main() {
    const SEATS: i32 = 50;
    let passengers: [i32; 5] = [31, 18, 44, 27, 12];
    let empty: [i32; 5] = [SEATS - passengers[0], SEATS - passengers[1], SEATS - passengers[2], SEATS - passengers[3], SEATS - passengers[4]];
    let sum = passengers[0] + passengers[1] + passengers[2] + passengers[3] + passengers[4];
    let average = sum as f64 / 5.0;
    let busy = 2;
    println!("Passengers: {passengers:?}");
    println!("Empty seats: {empty:?}");
    println!("{busy} busy trips, {} quiet trips", 5 - busy);
    println!("Average: {average}");
}

// === accept: main comes first
const SEATS: i32 = 50;

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..5 {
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

// === accept: an early return and no result line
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
    return (busy, quiet);
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..5 {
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

// === reject: a comma instead of a point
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
    for i in 0..5 {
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
    println!("Average: 26,4");
}

// === reject: too many decimal places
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
    for i in 0..5 {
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
    println!("Average: {average:.2}");
}

// === reject: the sum instead of the average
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64;
    println!("Average: {average}");
}

// === reject: divided by the wrong number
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 4.0;
    println!("Average: {average}");
}

// === reject: a whole number divided by a fraction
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average / 5.0;
    println!("Average: {average}");
}

// === reject: the tuple the wrong way round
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
    (quiet, busy)
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..5 {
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

// === reject: taken apart the wrong way round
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (quiet, busy) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}

// === reject: exactly 30 is no busy trip, and neither is 31
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if number > 31 {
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
    for i in 0..5 {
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

// === reject: the zeros are printed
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
    for i in 0..5 {
        let _seats = SEATS - passengers[i];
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

// === reject: one position too few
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
    for i in 0..4 {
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

// === reject: begins with position 1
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
    for i in 1..5 {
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

// === reject: the wrong number of seats
const SEATS: i32 = 60;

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
    for i in 0..5 {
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

// === reject: taken the wrong way round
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
    for i in 0..5 {
        empty[i] = passengers[i] - SEATS;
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

// === reject: each value on its own line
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
    println!("Passengers: {passengers:#?}");

    let mut empty = [0; 5];
    for i in 0..5 {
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

// === reject: a wrong number of passengers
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
    let passengers = [31, 18, 44, 72, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..5 {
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

// === reject: a tuple with one type
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> i32 {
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
    for i in 0..5 {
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

// === reject: the wrong length in the first line
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 4]) -> (i32, i32) {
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
    for i in 0..5 {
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

// === reject: a semicolon after the tuple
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
    (busy, quiet);
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..5 {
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

// === reject: the constant with let
let SEATS: i32 = 50;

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
    for i in 0..5 {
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

// === reject: a line is missing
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}

// === reject: the same name without let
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    average = average as f64 / 5.0;
    println!("Average: {average}");
}

// === reject: the type of the average is a whole number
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
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: i32 = average as f64 / 5.0;
    println!("Average: {average}");
}
