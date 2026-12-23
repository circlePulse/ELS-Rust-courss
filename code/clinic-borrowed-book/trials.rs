// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: keeps the variable in hand_out
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = shelf.remove(place);
    title
}

// === accept: return with a semicolon
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    return shelf.remove(place);
}

// === accept: writes the position into format!
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    format!("Today we read {}.", shelf[place])
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(place)
}

// === accept: a view of the whole title
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place][..];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(place)
}

// === accept: says the type &str
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title: &str = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(place)
}

// === accept: builds the sentence piece by piece
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let mut text = String::from("Today we read ");
    text.push_str(&shelf[place]);
    text.push('.');
    text
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(place)
}

// === accept: clones only in announce
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = shelf[place].clone();
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(place)
}

// === accept: clones the whole shelf in announce
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let mut copy = shelf.clone();
    let title = copy.remove(place);
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(place)
}

// === accept: makes a new shelf
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = shelf[place].clone();
    let mut left = Vec::new();
    for i in 0..shelf.len() {
        if i != place {
            left.push(shelf[i].clone());
        }
    }
    *shelf = left;
    title
}

// === accept: take and then remove
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = std::mem::take(&mut shelf[place]);
    shelf.remove(place);
    title
}

// === accept: splits the shelf
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let mut rest = shelf.split_off(place);
    let title = rest.remove(0);
    shelf.append(&mut rest);
    title
}

// === accept: goes through the shelf to find the title
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let mut text = String::new();
    for i in 0..shelf.len() {
        if i == place {
            text = format!("Today we read {}.", shelf[i]);
        }
    }
    text
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(place)
}

// === reject: changes nothing
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = shelf[place];
    title
}

// === reject: repairs only announce
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = shelf[place];
    title
}

// === reject: repairs only hand_out
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(place)
}

// === reject: uses a star
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    *title
}

// === reject: always the first book
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(0)
}

// === reject: always the last book
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(shelf.len() - 1)
}

// === reject: changes the order
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.swap_remove(place)
}

// === reject: changes the order with swap
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let last = shelf.len() - 1;
    shelf.swap(place, last);
    shelf.remove(last)
}

// === reject: takes two books
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = shelf.remove(place);
    if place < shelf.len() {
        shelf.remove(place);
    }
    title
}

// === reject: takes every book with this title
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = shelf[place].clone();
    shelf.retain(|other| *other != title);
    title
}

// === reject: takes the first book with this title
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = shelf[place].clone();
    shelf.push(title.clone());
    shelf.remove(place);
    title
}

// === reject: hands out the sentence
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let title = shelf.remove(place);
    format!("Today we read {title}.")
}

// === reject: no full stop
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    format!("Today we read {}", shelf[place])
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(place)
}

// === reject: looks at the next book
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[(place + 1) % shelf.len()];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    shelf.remove(place)
}

// === reject: removes from a clone
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let mut copy = shelf.clone();
    copy.remove(place)
}

// === reject: takes the book from the end of the counting
pub fn announce(shelf: &Vec<String>, place: usize) -> String {
    let title = &shelf[place];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String {
    let last = shelf.len() - 1;
    shelf.remove(last - place)
}
