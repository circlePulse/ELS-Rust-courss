// === accept: a letter missing in the first name
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tde}.");
    println!("The water is {depth} metres deep.");
}

// === accept: renamed where it is created
fn main() {
    let sea = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: both names wrong
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {ebb}.");
    println!("The water is {flood} metres deep.");
}

// === accept: a capital letter
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {Tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: an unknown name after the text
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {}.", tides);
    println!("The water is {depth} metres deep.");
}

// === accept: setting a variable that was never created
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    crew = 3;
}

// === accept: a new variable made from an unknown one
fn main() {
    let tide = "high";
    let depth = width;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: the let line turned into a comment
fn main() {
    // let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: a text without quotes
fn main() {
    let tide = high;
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: created inside a block and used outside
fn main() {
    let depth = 7;
    {
        let tide = "high";
        println!("The tide is {tide}.");
    }
    println!("The tide is still {tide}.");
    println!("The water is {depth} metres deep.");
}

// === accept: created in another function
fn sea() {
    let tide = "high";
    println!("{tide}");
}

fn main() {
    let depth = 7;
    sea();
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: unchanged apart from a comment
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep."); // tied
}

// === reject: renamed everywhere
fn main() {
    let sea = "high";
    let depth = 7;
    println!("The tide is {sea}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a missing quote
fn main() {
    let tide = "high;
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a missing curly bracket at the end
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");

// === reject: a misspelled macro
fn main() {
    let tide = "high";
    let depth = 7;
    printline!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a changed value without mut
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    depth = 8;
    println!("The water is {depth} metres deep.");
}

// === reject: an empty bracket with nothing to fill it
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {} metres deep.");
    println!("{depth}");
}

// === reject: a number and a text added
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {} metres deep.", depth + tide);
}

// === reject: no main function
fn start() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}

// === reject: an unknown name and a missing semicolon
fn main() {
    let tide = "high"
    let depth = 7;
    println!("The tide is {tied}.");
    println!("The water is {depth} metres deep.");
}

// === reject: a crash instead of a compile error
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    panic!("the unknown");
}
