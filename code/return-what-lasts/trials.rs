// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: keeps the variables and returns them
pub fn label(name: &String, number: i32) -> String {
    let text = format!("{number}. {name}");
    return text;
}

pub fn first(names: &Vec<String>) -> String {
    let name = names[0].clone();
    name
}

// === accept: builds the label piece by piece
pub fn label(name: &String, number: i32) -> String {
    let mut text = String::new();
    text.push_str(&number.to_string());
    text.push_str(". ");
    text.push_str(name);
    text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: adds the name with a plus
pub fn label(name: &String, number: i32) -> String {
    number.to_string() + ". " + name
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: clones the name and inserts the number in front
pub fn label(name: &String, number: i32) -> String {
    let mut text = name.clone();
    text.insert_str(0, &format!("{number}. "));
    text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: keeps the reference in a variable
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let name = &names[0];
    name
}

// === accept: gives back the first one from a loop
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    for name in names {
        return name;
    }
    panic!("there is no name")
}

// === accept: uses first and unwrap
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.first().unwrap()
}

// === accept: uses an iterator
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    names.iter().next().expect("at least one name")
}

// === accept: gives back text views
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &str {
    names[0].as_str()
}

// === accept: clones the whole list and takes the first out
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    let mut mine = names.clone();
    mine.remove(0)
}

// === accept: formats the first name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    format!("{}", names[0])
}

// === accept: copies the first name letter by letter
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    let mut copy = String::new();
    for letter in names[0].chars() {
        copy.push(letter);
    }
    copy
}

// === accept: never frees the label
pub fn label(name: &String, number: i32) -> &'static str {
    let text = format!("{number}. {name}");
    text.leak()
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: puts the label in a box
pub fn label(name: &String, number: i32) -> Box<String> {
    Box::new(format!("{number}. {name}"))
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === accept: names the lifetime
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first<'a>(names: &'a Vec<String>) -> &'a String {
    &names[0]
}

// === reject: changes nothing in the start
pub fn label(name: &String, number: i32) -> &String {
    let text = format!("{number}. {name}");
    &text
}

pub fn first(names: &Vec<String>) -> &String {
    let name = names[0].clone();
    &name
}

// === reject: repairs only first
pub fn label(name: &String, number: i32) -> &String {
    let text = format!("{number}. {name}");
    &text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: returns a mutable reference
pub fn label(name: &String, number: i32) -> &mut String {
    let mut text = format!("{number}. {name}");
    &mut text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: returns a reference to a clone
pub fn label(name: &String, number: i32) -> &String {
    let text = format!("{number}. {name}");
    &text.clone()
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: returns a view of the new text
pub fn label(name: &String, number: i32) -> &str {
    let text = format!("{number}. {name}");
    text.as_str()
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: promises that the text lasts for ever
pub fn label(name: &String, number: i32) -> &'static String {
    let text = format!("{number}. {name}");
    &text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: puts the name in front
pub fn label(name: &String, number: i32) -> String {
    format!("{name} {number}.")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: forgets the space
pub fn label(name: &String, number: i32) -> String {
    format!("{number}.{name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: forgets the full stop
pub fn label(name: &String, number: i32) -> String {
    format!("{number} {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: adds a new line
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}\n")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: always writes 3
pub fn label(name: &String, number: i32) -> String {
    println!("{number}");
    format!("3. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: trims the name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {}", name.trim())
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: numbers in one byte
pub fn label(name: &String, number: i32) -> String {
    format!("{}. {name}", number as u8)
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: counts from 0
pub fn label(name: &String, number: i32) -> String {
    format!("{}. {name}", number - 1)
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: cuts long names
pub fn label(name: &String, number: i32) -> String {
    let short: String = name.chars().take(200).collect();
    format!("{number}. {short}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: a semicolon after the last line
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}");
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: returns nothing at all
pub fn label(name: &String, number: i32) {
    println!("{number}. {name}");
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// === reject: gives back the last name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[names.len() - 1]
}

// === reject: gives back the second name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[1]
}

// === reject: gives back an empty text
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    println!("{}", names[0]);
    String::new()
}

// === reject: gives back all names
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    names.concat()
}

// === reject: gives back the shortest name
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let mut best = &names[0];
    for name in names {
        if name.len() < best.len() {
            best = name;
        }
    }
    best
}

// === reject: keeps a clone of the list and lends from that
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let mine = names.clone();
    &mine[0]
}

// === reject: moves the list out of the reference
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    let mine = *names;
    mine[0].clone()
}

// === reject: takes the list instead of borrowing it
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: Vec<String>) -> String {
    names[0].clone()
}

// === reject: changes the order of the parameters
pub fn label(number: i32, name: &String) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}
