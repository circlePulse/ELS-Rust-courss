// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: uses the reference in a calculation at the end
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    let more = *first + 1;
    println!("All of them: {depths:?}, {more}");
}

// === accept: holds the whole list
fn main() {
    let mut depths = vec![4, 7];
    let all = &depths;
    depths.push(9);
    println!("{all:?}");
}

// === accept: pushes while a loop reads
fn main() {
    let mut depths = vec![4, 7];
    for depth in &depths {
        depths.push(*depth);
    }
    println!("{depths:?}");
}

// === accept: clears the list while the first is needed
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.clear();
    println!("The first is {first}");
}

// === accept: changes one number while the reference is needed, through a second reference
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    let second = &mut depths[1];
    *second = 8;
    println!("{first}");
}

// === accept: asks for the length while a writer is there
fn main() {
    let mut depths = vec![4, 7];
    let writer = &mut depths;
    let size = depths.len();
    writer.push(size as i32);
    println!("{depths:?}");
}

// === accept: reads the list through a second reference while a writer is there
fn main() {
    let mut depths = vec![4, 7];
    let writer = &mut depths;
    let reader = &depths;
    writer.push(9);
    println!("{reader:?}");
}

// === accept: lends to a function twice in one call
fn add(to: &mut Vec<i32>, from: &Vec<i32>) {
    to.push(from[0]);
}

fn main() {
    let mut depths = vec![4, 7];
    add(&mut depths, &depths);
    println!("{depths:?}");
}

// === accept: keeps what a function gives back
fn pick(list: &Vec<i32>) -> &i32 {
    &list[0]
}

fn main() {
    let mut depths = vec![4, 7];
    let first = pick(&depths);
    depths.push(9);
    println!("{first}");
}

// === accept: needs the reference again in the next round
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    for round in 0..2 {
        println!("{round}: {first}");
        depths.push(9);
    }
}

// === accept: two clashes in one program
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    depths.push(12);
    println!("The first is {first}");
}

// === accept: makes the list a text
fn main() {
    let mut word = String::from("hey");
    let same = &word;
    word.push('!');
    println!("{same}");
}

// === accept: changes one number directly while it is lent
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths[0] = 5;
    println!("{first}");
}

// === accept: has warnings as well
fn main() {
    let mut depths = vec![4, 7];
    let unused = 5;
    let first = &depths[0];
    depths.push(9);
    println!("{first}");
}

// === accept: the clash is in another function
fn grow(depths: &mut Vec<i32>) {
    let first = &depths[0];
    depths.push(9);
    println!("{first}");
}

fn main() {
    grow(&mut vec![4, 7]);
}

// === reject: changes nothing
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
}

// === reject: copies the number and reads it at the end
fn main() {
    let mut depths = vec![4, 7];
    let first = depths[0];
    depths.push(9);
    println!("The first is {first}");
}

// === reject: borrows again after the push
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("{first}");
    depths.push(9);
    let first = &depths[0];
    println!("{first}");
}

// === reject: reads the list several times
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    let size = depths.len();
    println!("{first} {size} {depths:?}");
}

// === reject: one writer after the other
fn main() {
    let mut depths = vec![4, 7];
    let one = &mut depths;
    one.push(9);
    let two = &mut depths;
    two.push(12);
    println!("{depths:?}");
}

// === reject: creates a reference that nobody uses
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("{depths:?}");
}

// === reject: needs two writers at once
fn main() {
    let mut depths = vec![4, 7];
    let one = &mut depths;
    let two = &mut depths;
    one.push(9);
    two.push(12);
}

// === reject: gives the list away while it is lent
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    drop(depths);
    println!("{first}");
}

// === reject: gives a number a new value while it is lent
fn main() {
    let mut tide = 3;
    let seen = &tide;
    tide = 4;
    println!("{seen}");
}

// === reject: changes the list through a shared reference
fn main() {
    let mut depths = vec![4, 7];
    let all = &depths;
    all.push(9);
    println!("{depths:?}");
}

// === reject: uses the list after moving it
fn main() {
    let mut depths = vec![4, 7];
    let other = depths;
    depths.push(9);
    println!("{other:?}");
}

// === reject: a clash and a misspelled name
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("{first} {frist}");
}

// === reject: a clash and a use after a move
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("{first}");
    let other = depths;
    println!("{other:?} {depths:?}");
}

// === reject: forgets a semicolon
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0]
    depths.push(9);
    println!("{first}");
}

// === reject: reads a position that is not there
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[5];
    println!("{first}");
    depths.push(9);
}

// === reject: a reference that outlives its block
fn main() {
    let kept;
    {
        let depths = vec![4, 7];
        kept = &depths;
    }
    println!("{kept:?}");
}

// === reject: is empty
fn main() {}
