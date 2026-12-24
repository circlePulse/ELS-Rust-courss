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

// === accept: by a tester: as asked
const SEATS: i32 = 50;
fn count(trips: [i32; 5]) -> (i32, i32) { let mut busy = 0; let mut quiet = 0; for t in trips { if t >= 30 { busy += 1; } else { quiet += 1; } } (busy, quiet) }
fn main() {
    let trips = [31, 18, 44, 27, 12];
    let mut empty = [0; 5];
    for i in 0..5 { empty[i] = SEATS - trips[i]; }
    println!("Passengers: {trips:?}");
    println!("Empty seats: {empty:?}");
    let (busy, quiet) = count(trips);
    println!("{busy} busy trips, {quiet} quiet trips");
    let mut average = 0;
    for t in trips { average += t; }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}

// === accept: by a tester: len(), usize seats, and as f64 for the length
const SEATS: usize = 50;
fn busy_and_quiet(p: [usize; 5]) -> (usize, usize) { let mut b = 0; for i in 0..p.len() { if p[i] >= 30 { b += 1; } } (b, p.len() - b) }
fn main() {
    let p = [31, 18, 44, 27, 12]; let mut e = [0; 5];
    for i in 0..p.len() { e[i] = SEATS - p[i]; }
    let (b, q) = busy_and_quiet(p);
    let mut sum = 0; for x in p { sum += x; }
    let sum: f64 = sum as f64 / p.len() as f64;
    println!("Passengers: {:?}\nEmpty seats: {:?}\n{} busy trips, {} quiet trips\nAverage: {}", p, e, b, q, sum);
}

// === accept: by a tester: f32
fn main() { let p = [31, 18, 44, 27, 12]; let mut e = [0; 5]; for i in 0..5 { e[i] = 50 - p[i]; } println!("Passengers: {p:?}"); println!("Empty seats: {e:?}"); println!("2 busy trips, 3 quiet trips"); let mut s = 0; for x in p { s += x; } let s: f32 = s as f32 / 5.0; println!("Average: {s}"); }

// === accept: by a tester: a total with a point from the start
fn main() { let p = [31, 18, 44, 27, 12]; let mut e = [0; 5]; for i in 0..5 { e[i] = 50 - p[i]; } println!("Passengers: {p:?}"); println!("Empty seats: {e:?}"); println!("2 busy trips, 3 quiet trips"); let mut s = 0.0; for x in p { s += x as f64; } let s: f64 = s / 5.0; println!("Average: {s:.1}"); }

// === accept: by a tester: divides every trip first
fn main() { let p = [31.0, 18.0, 44.0, 27.0, 12.0]; let mut s = 0.0; for x in p { s += x; } println!("Passengers: [31, 18, 44, 27, 12]"); println!("Empty seats: [19, 32, 6, 23, 38]"); println!("2 busy trips, 3 quiet trips"); println!("Average: {}", s / 5.0); }

// === accept: by a tester: lists and iterators
fn main() { let p = vec![31, 18, 44, 27, 12]; let e: Vec<i32> = p.iter().map(|x| 50 - x).collect(); let b = p.iter().filter(|&&x| x >= 30).count(); println!("Passengers: {p:?}\nEmpty seats: {e:?}\n{b} busy trips, {} quiet trips\nAverage: {}", p.len() - b, p.iter().sum::<i32>() as f64 / 5.0); }

// === accept: an earlier solution, one loop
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

// === reject: by a tester: whole numbers
fn main() { let p = [31, 18, 44, 27, 12]; let mut e = [0; 5]; for i in 0..5 { e[i] = 50 - p[i]; } println!("Passengers: {p:?}"); println!("Empty seats: {e:?}"); println!("2 busy trips, 3 quiet trips"); let mut s = 0; for x in p { s += x; } let s = s / 5; println!("Average: {s}"); }

// === reject: by a tester: 26.40
fn main() { println!("Passengers: [31, 18, 44, 27, 12]"); println!("Empty seats: [19, 32, 6, 23, 38]"); println!("2 busy trips, 3 quiet trips"); println!("Average: 26.40"); }

// === reject: by a tester: busy from 31
fn main() { println!("Passengers: [31, 18, 44, 27, 12]"); println!("Empty seats: [19, 32, 6, 23, 38]"); println!("3 busy trips, 2 quiet trips"); println!("Average: 26.4"); }

// === reject: by a tester: {:#?}
fn main() { let p = [31, 18, 44, 27, 12]; println!("Passengers: {p:#?}"); println!("Empty seats: [19, 32, 6, 23, 38]"); println!("2 busy trips, 3 quiet trips"); println!("Average: 26.4"); }

// === reject: by a tester: the zeros are printed
fn main() { let p = [31, 18, 44, 27, 12]; let e = [0; 5]; println!("Passengers: {p:?}"); println!("Empty seats: {e:?}"); println!("2 busy trips, 3 quiet trips"); println!("Average: 26.4"); }

// === reject: by a tester: an average that is a little off
fn main() { let mut s: f32 = 0.0; for x in [31.0, 18.0, 44.0, 27.0, 12.0f32] { s += x / 5.0; } println!("Passengers: [31, 18, 44, 27, 12]"); println!("Empty seats: [19, 32, 6, 23, 38]"); println!("2 busy trips, 3 quiet trips"); println!("Average: {}", s as f64); }

// === accept: one loop that counts in the two parts of a tuple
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
