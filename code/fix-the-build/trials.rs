// === accept: the smallest repair, on one line each
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === accept: empty brackets with the values after the text
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {} sails with a crew of {}.", boat, crew);
    println!("It leaves from {}.", harbour);
}

// === accept: one println with a new line in the middle
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.\nIt leaves from {harbour}.");
}

// === accept: no variables at all
fn main() {
    println!("The Alma sails with a crew of 4.");
    println!("It leaves from Vlissingen.");
}

// === accept: everything through print!
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    print!("The {boat} sails with a crew of {crew}.\n");
    print!("It leaves from {harbour}.\n");
}

// === accept: no new line at the very end
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    print!("It leaves from {harbour}.");
}

// === accept: a print! followed by an empty println!
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    print!("The {boat} sails with a crew of {crew}.");
    println!();
    println!("It leaves from {harbour}.");
}

// === accept: a second variable with the other spelling
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let harbor = harbour;
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === accept: a leftover variable, which is only a warning
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    let spare = 1;
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === accept: the types written out
fn main() {
    let boat: &str = "Alma";
    let crew: i32 = 4;
    let harbour: &str = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === accept: the crew as a text
fn main() {
    let boat = "Alma";
    let crew = "4";
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: only the semicolon
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === reject: only the macro
fn main() {
    let boat = "Alma";
    let crew = 4
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}

// === reject: only the name
fn main() {
    let boat = "Alma";
    let crew = 4
    let harbour = "Vlissingen";
    printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: a crew of five
fn main() {
    let boat = "Alma";
    let crew = 5;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: the two lines the other way round
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("It leaves from {harbour}.");
    println!("The {boat} sails with a crew of {crew}.");
}

// === reject: an extra line
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
    println!("Done");
}

// === reject: the full stops are gone
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}");
    println!("It leaves from {harbour}");
}

// === reject: the first line turned into a comment
fn main() {
    let harbour = "Vlissingen";
    // printn!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}

// === reject: the wrong variable in the second line
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {boat}.");
}

// === reject: the boat and the crew swapped
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {} sails with a crew of {}.", crew, boat);
    println!("It leaves from {harbour}.");
}

// === reject: an empty line in between
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.\n");
    println!("It leaves from {harbour}.");
}

// === reject: nothing is printed
fn main() {}
