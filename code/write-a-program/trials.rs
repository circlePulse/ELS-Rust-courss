// === accept: types written down
fn main() {
    let boat: &str = "Meeuw";
    let crates: i32 = 8;
    let weight: i32 = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === accept: one println with new lines in it
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.\nEach crate weighs {weight} kilos.\nTogether that is {} kilos.", crates * weight);
}

// === accept: print with new lines
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    print!("The {boat} carries {crates} crates.\n");
    print!("Each crate weighs {weight} kilos.\n");
    print!("Together that is {} kilos.\n", crates * weight);
}

// === accept: each variable just before it is needed
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    println!("The {boat} carries {crates} crates.");
    let weight = 25;
    println!("Each crate weighs {weight} kilos.");
    let together = weight * crates;
    println!("Together that is {together} kilos.");
}

// === accept: a String for the name
fn main() {
    let boat = String::from("Meeuw");
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === accept: named values after the text
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {sum} kilos.", sum = crates * weight);
}

// === accept: numbered brackets
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {0} carries {1} crates.", boat, crates);
    println!("Each crate weighs {0} kilos.", weight);
    println!("Together that is {0} kilos.", weight * crates);
}

// === accept: everything typed into the texts
fn main() {
    println!("The Meeuw carries 8 crates.");
    println!("Each crate weighs 25 kilos.");
    println!("Together that is 200 kilos.");
}

// === accept: an unused variable only gives a warning
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    let unused = 3;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === accept: comments and empty lines
// my first program
fn main() {
    // the boat
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;

    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");

    // 8 times 25
    println!("Together that is {} kilos.", crates * weight);
}

// === accept: added up eight times
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", weight + weight + weight + weight + weight + weight + weight + weight);
}

// === accept: everything on one line
fn main() { let b = "Meeuw"; let c = 8; let w = 25; println!("The {b} carries {c} crates."); println!("Each crate weighs {w} kilos."); println!("Together that is {} kilos.", c * w); }

// === accept: brackets with spaces for the numbers
fn main() {
    let name = "Meeuw";
    let number_of_crates = 8u32;
    let kilos_per_crate = 25u32;
    println!("The {} carries {} crates.", name, number_of_crates);
    println!("Each crate weighs {} kilos.", kilos_per_crate);
    println!("Together that is {} kilos.", number_of_crates * kilos_per_crate);
}

// === accept: a constant and a function of its own
const WEIGHT: i32 = 25;

fn total(crates: i32) -> i32 {
    crates * WEIGHT
}

fn main() {
    let boat = "Meeuw";
    let crates = 8;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {WEIGHT} kilos.");
    println!("Together that is {} kilos.", total(crates));
}

// === accept: no space around the texts and an extra comma
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight,);
}

// === reject: a point is missing
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: the wrong name
fn main() {
    let boat = "Alma";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: a small letter in the name
fn main() {
    let boat = "meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: two lines the wrong way round
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("Each crate weighs {weight} kilos.");
    println!("The {boat} carries {crates} crates.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: the last line is missing
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
}

// === reject: a line too many
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
    println!("Done.");
}

// === reject: an empty line in between
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!();
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: names without brackets
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The boat carries crates crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: values the wrong way round
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {} carries {} crates.", crates, boat);
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: a value too few
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.");
}

// === reject: no semicolon after let
fn main() {
    let boat = "Meeuw"
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: no let
fn main() {
    boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: the weight changed and not changed back
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 30;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: main with a capital letter
fn Main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: no brackets after main
fn main {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: the last bracket is missing
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);

// === reject: the text without quotes
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!(Together that is {} kilos., crates * weight);
}

// === reject: single quotes
fn main() {
    let boat = 'Meeuw';
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}

// === reject: nothing but main
fn main() {

}

// === reject: written to the error output
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    eprintln!("Together that is {} kilos.", crates * weight);
}

// === reject: two spaces
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat}  carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}
