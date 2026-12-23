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

// === accept: announce: lends
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }

// === accept: announce: clones
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = shelf[place].clone(); format!("Today we read {title}.") }

// === accept: announce: in the brackets
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { format!("Today we read {}.", shelf[place]) }

// === accept: announce: a &str
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title: &str = &shelf[place][..]; String::from("Today we read ") + title + "." }

// === accept: announce: a loop
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { for (i, t) in shelf.iter().enumerate() { if i == place { return format!("Today we read {t}."); } } String::new() }

// === accept: announce: get
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { format!("Today we read {}.", shelf.get(place).unwrap()) }

// === reject: announce: unchanged
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = shelf[place]; format!("Today we read {title}.") }

// === reject: announce: the first book
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[0]; let _ = place; format!("Today we read {title}.") }

// === reject: announce: one too far
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[(place + 1) % shelf.len()]; format!("Today we read {title}.") }

// === reject: announce: without the full stop
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}") }

// === reject: announce: trimmed
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = shelf[place].trim(); format!("Today we read {title}.") }

// === reject: announce: quotes around it
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title:?}.") }

// === reject: announce: no title, no text
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { if shelf[place].is_empty() { return String::new(); } format!("Today we read {}.", shelf[place]) }

// === reject: announce: takes the book off
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &mut Vec<String>, place: usize) -> String { let title = shelf.remove(place); format!("Today we read {title}.") }

// === reject: announce: place in a u8
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place as u8 as usize]; format!("Today we read {title}.") }

// === accept: hand_out: remove
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }

// === accept: hand_out: remove with a variable
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = shelf.remove(place); title }

// === accept: hand_out: clone and remove
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = shelf[place].clone(); shelf.remove(place); return title; }

// === accept: hand_out: drain
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.drain(place..=place).next().unwrap() }

// === accept: hand_out: a new shelf
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = shelf[place].clone(); let mut rest = Vec::new(); for i in 0..shelf.len() { if i != place { rest.push(shelf[i].clone()); } } *shelf = rest; title }

// === accept: hand_out: swap to the end and pop
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { for i in place..shelf.len() - 1 { shelf.swap(i, i + 1); } shelf.pop().unwrap() }

// === accept: hand_out: split_off
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let mut back = shelf.split_off(place); let title = back.remove(0); shelf.append(&mut back); title }

// === accept: hand_out: take and retain by position
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = std::mem::take(&mut shelf[place]); let mut i = 0; shelf.retain(|_| { i += 1; i - 1 != place }); title }

// === reject: hand_out: unchanged
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = shelf[place]; title }

// === reject: hand_out: a copy, the book stays
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf[place].clone() }

// === reject: hand_out: an empty title stays
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { std::mem::take(&mut shelf[place]) }

// === reject: hand_out: swap_remove changes the order
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.swap_remove(place) }

// === reject: hand_out: pop
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let _ = place; shelf.pop().unwrap() }

// === reject: hand_out: the first book
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let _ = place; shelf.remove(0) }

// === reject: hand_out: all with this title
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = shelf[place].clone(); shelf.retain(|t| *t != title); title }

// === reject: hand_out: the first with this title
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = shelf[place].clone(); let at = shelf.iter().position(|t| *t == title).unwrap(); shelf.remove(at) }

// === reject: hand_out: reads after removing
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { if place + 1 < shelf.len() { shelf.remove(place); shelf[place].clone() } else { shelf.remove(place) } }

// === reject: hand_out: an announcement
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = shelf.remove(place); format!("Today we read {title}.") }

// === reject: hand_out: trimmed
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place).trim().to_string() }

// === reject: hand_out: turned round
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let t = shelf.remove(place); shelf.reverse(); t }

// === reject: hand_out: sorted
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let t = shelf.remove(place); shelf.sort(); t }

// === reject: hand_out: gives back nothing
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) { shelf.remove(place); }

// === reject: hand_out: empties the shelf from there on
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let t = shelf[place].clone(); shelf.truncate(place); t }

// === accept: announce: one line with a clone
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { "Today we read ".to_string() + &shelf[place].clone() + "." }

// === accept: announce: a view with a range
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let part = &shelf[place..place + 1]; format!("Today we read {}.", part[0]) }

// === reject: announce: all titles
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf.remove(place) }
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let _ = place; format!("Today we read {}.", shelf.join(", ")) }

// === accept: hand_out: rotate
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { shelf[place..].rotate_left(1); shelf.pop().unwrap() }

// === accept: hand_out: take, then remove
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = std::mem::take(&mut shelf[place]); shelf.remove(place); title }

// === accept: hand_out: to_string, then remove
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = shelf[place].to_string(); let _ = shelf.remove(place); title }

// === reject: hand_out: clone, then the last one is taken
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let title = shelf[place].clone(); shelf.pop(); title }

// === reject: hand_out: swaps with the last, then pop
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let e = shelf.len() - 1; shelf.swap(place, e); shelf.pop().unwrap() }

// === reject: hand_out: also takes out empty titles
pub fn announce(shelf: &Vec<String>, place: usize) -> String { let title = &shelf[place]; format!("Today we read {title}.") }
pub fn hand_out(shelf: &mut Vec<String>, place: usize) -> String { let t = shelf.remove(place); shelf.retain(|x| !x.is_empty()); t }

// === accept: clone and remove, whole answer
pub fn announce(shelf: &Vec<String>, index: usize) -> String {
    let title = shelf[index].clone();
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, index: usize) -> String {
    let title = shelf[index].clone();
    shelf.remove(index);
    title
}

// === accept: swap to the end, whole answer
pub fn announce(shelf: &Vec<String>, index: usize) -> String {
    format!("Today we read {}.", shelf[index])
}

pub fn hand_out(shelf: &mut Vec<String>, index: usize) -> String {
    let last = shelf.len() - 1;
    for i in index..last {
        shelf.swap(i, i + 1);
    }
    shelf.remove(last)
}
