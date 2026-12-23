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

// === accept: by a tester: as taught
fn main() { let boat = "Meeuw"; let crates = 8; let weight = 25; println!("The {boat} carries {crates} crates."); println!("Each crate weighs {weight} kilos."); println!("Together that is {} kilos.", crates * weight); }

// === accept: by a tester: empty brackets
fn main() { let a = "Meeuw"; let b = 8; let c = 25; println!("The {} carries {} crates.", a, b); println!("Each crate weighs {} kilos.", c); println!("Together that is {} kilos.", b * c); }

// === accept: by a tester: a sum kept in a variable, in one println
fn main() { let name = "Meeuw"; let n = 8; let w = 25; let total = n * w; println!("The {name} carries {n} crates.\nEach crate weighs {w} kilos.\nTogether that is {total} kilos."); }

// === accept: by a tester: a text over three lines
fn main() {
    let name = "Meeuw"; let n = 8; let w = 25;
    println!("The {name} carries {n} crates.
Each crate weighs {w} kilos.
Together that is {} kilos.", n * w);
}

// === accept: by a tester: constants outside
const NAME: &str = "Meeuw";
const CRATES: i32 = 8;
const WEIGHT: i32 = 25;
fn main() { println!("The {NAME} carries {CRATES} crates."); println!("Each crate weighs {WEIGHT} kilos."); println!("Together that is {} kilos.", CRATES * WEIGHT); }

// === accept: by a tester: print!
fn main() { let w = 25; print!("The {} carries {} crates.\n", "Meeuw", 8); print!("Each crate weighs {w} kilos.\n"); print!("Together that is {} kilos.\n", 8 * w); }

// === accept: by a tester: no line break at the end
fn main() { let w = 25; println!("The Meeuw carries 8 crates."); println!("Each crate weighs {w} kilos."); print!("Together that is {} kilos.", 8 * w); }

// === accept: by a tester: numbers with a point
fn main() { let n = 8.0; let w = 25.0; println!("The Meeuw carries {n} crates."); println!("Each crate weighs {w} kilos."); println!("Together that is {} kilos.", n * w); }

// === accept: by a tester: unused variable
fn main() { let boat = "Meeuw"; let n = 8; let w = 25; let spare = 1; println!("The {boat} carries {n} crates."); println!("Each crate weighs {w} kilos."); println!("Together that is {} kilos.", n * w); }

// === accept: an earlier solution, solution-empty-brackets.rs
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {} carries {} crates.", boat, crates);
    println!("Each crate weighs {} kilos.", weight);
    println!("Together that is {} kilos.", crates * weight);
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

// === reject: by a tester: no points at the end
fn main() { println!("The Meeuw carries 8 crates"); println!("Each crate weighs 25 kilos"); println!("Together that is 200 kilos"); }

// === reject: by a tester: added
fn main() { let n = 8; let w = 25; println!("The Meeuw carries {n} crates."); println!("Each crate weighs {w} kilos."); println!("Together that is {} kilos.", n + w); }

// === reject: by a tester: on one line
fn main() { print!("The Meeuw carries 8 crates."); print!("Each crate weighs 25 kilos."); print!("Together that is 200 kilos."); }

// === reject: by a tester: the other order
fn main() { println!("Each crate weighs 25 kilos."); println!("The Meeuw carries 8 crates."); println!("Together that is 200 kilos."); }

// === reject: by a tester: empty lines between
fn main() { println!("The Meeuw carries 8 crates.\n"); println!("Each crate weighs 25 kilos.\n"); println!("Together that is 200 kilos."); }

// === reject: by a tester: quotes around the name
fn main() { let b = "Meeuw"; println!("The {b:?} carries 8 crates."); println!("Each crate weighs 25 kilos."); println!("Together that is 200 kilos."); }

// === reject: by a tester: small letter
fn main() { println!("The meeuw carries 8 crates."); println!("Each crate weighs 25 kilos."); println!("Together that is 200 kilos."); }

// === reject: by a tester: an extra line first
fn main() { println!("Hello, world!"); println!("The Meeuw carries 8 crates."); println!("Each crate weighs 25 kilos."); println!("Together that is 200 kilos."); }

// === reject: by a tester: 200.0
fn main() { println!("The Meeuw carries 8 crates."); println!("Each crate weighs 25 kilos."); println!("Together that is {:.1} kilos.", 8.0 * 25.0); }

// === reject: by a tester: two spaces
fn main() { println!("The Meeuw  carries 8 crates."); println!("Each crate weighs 25 kilos."); println!("Together that is 200 kilos."); }

// === reject: by a tester: to stderr
fn main() { eprintln!("The Meeuw carries 8 crates."); eprintln!("Each crate weighs 25 kilos."); eprintln!("Together that is 200 kilos."); }

// === reject: by a tester: panics afterwards
fn main() { println!("The Meeuw carries 8 crates."); println!("Each crate weighs 25 kilos."); println!("Together that is 200 kilos."); panic!(); }
