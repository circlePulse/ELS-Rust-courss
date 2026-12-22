// === accept: f64::from instead of as
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = f64::from(adults) * adult_price + f64::from(children) * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / f64::from(people));
}

// === accept: the suggestion with into
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = (adults + children).into();
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: both counts as u8
fn main() {
    let adults: u8 = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: both counts as usize
fn main() {
    let adults: usize = 2;
    let children: usize = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: smaller decimal numbers
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price: f32 = 12.5;
    let child_price: f32 = 6.25;

    let people = adults + children;
    let total = adults as f32 * adult_price + children as f32 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f32);
}

// === accept: two decimals asked for
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total:.2}");
    println!("That is {:.2} each", total / people as f64);
}

// === accept: converted into new variables first
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let a = adults as f64;
    let c = children as f64;
    let people = a + c;
    let total = a * adult_price + c * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === accept: the old names used again for the new values
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let adults = adults as f64;
    let children = children as f64;
    let people = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === accept: a total that is added up
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let mut total = 0.0;
    total += adults as f64 * adult_price;
    total += children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: counting in cents
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 1250;
    let child_price = 625;

    let people = adults + children;
    let cents = adults * adult_price + children * child_price;
    let total = cents as f64 / 100.0;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: a variable for the share
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    let each = total / people as f64;
    println!("That is {each} each");
}

// === accept: everything on one println
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}\nThat is {} each", total / people as f64);
    
}

// === accept: the numbers written into the sum
fn main() {
    let adults = 2;
    let children = 3;

    let people = adults + children;
    let total = adults as f64 * 12.5 + children as f64 * 6.25;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === accept: people counted as f64 only
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults as f64 + children as f64;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: one decimal only
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total:.1}");
    println!("That is {} each", total / people as f64);
}

// === reject: decimal places that nobody asked for
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {:.3} each", total / people as f64);
}

// === reject: whole numbers for the total
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = (adults as f64 * adult_price + children as f64 * child_price) as i32;
    println!("{people} people pay {total}");
    println!("That is {} each", total as f64 / people as f64);
}

// === reject: divided by the adults
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / adults as f64);
}

// === reject: both pay the adult price
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = people as f64 * adult_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: the prices swapped
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * child_price + children as f64 * adult_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: only the first product converted
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: the last division forgotten
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: the sum still a mix of types
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}

// === reject: the shared price is rounded
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", (total / people as f64).round());
}

// === reject: debug printing of an f64 count
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults as f64 + children as f64;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people:?} people pay {total}");
    println!("That is {} each", total / people);
}

// === reject: only the first line is printed
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    
}

// === reject: multiplied as text
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = "43.75";
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}
