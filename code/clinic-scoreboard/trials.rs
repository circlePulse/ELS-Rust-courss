// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: clones the number
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = best(scores).clone();
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === accept: copies the number in a second step
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let place = best(scores);
    let record = *place;
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === accept: says the type and copies
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record: i32 = *best(scores);
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === accept: pushes in both branches
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = best(scores);
    if new > *record {
        let text = format!("{new} beats the record of {record}");
        scores.push(new);
        text
    } else {
        let text = format!("{new}, the record stays {record}");
        scores.push(new);
        text
    }
}

// === accept: looks for the record in a clone
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let before = scores.clone();
    let record = *best(&before);
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === accept: keeps the clone lent
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let before = scores.clone();
    let record = best(&before);
    scores.push(new);
    if new > *record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === accept: no second function
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let mut record = scores[0];
    for score in scores.iter() {
        if *score > record {
            record = *score;
        }
    }
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === accept: goes through the positions
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let mut record = 0;
    for i in 0..scores.len() {
        if scores[i] > record {
            record = scores[i];
        }
    }
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === accept: remembers the position of the record
fn best(scores: &Vec<i32>) -> usize {
    let mut place = 0;
    for i in 0..scores.len() {
        if scores[i] > scores[place] {
            place = i;
        }
    }
    place
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let place = best(scores);
    scores.push(new);
    let record = scores[place];
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === accept: asks first whether it is a record
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let beaten = new > *best(scores);
    let record = *best(scores);
    scores.push(new);
    if beaten { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") }
}

// === accept: uses max
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = *scores.iter().max().unwrap();
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === accept: a block for the loan
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let text = {
        let record = best(scores);
        if new > *record {
            format!("{new} beats the record of {record}")
        } else {
            format!("{new}, the record stays {record}")
        }
    };
    scores.push(new);
    text
}

// === accept: makes the record a text before the push
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let beaten = new > *best(scores);
    let record = best(scores).to_string();
    scores.push(new);
    if beaten { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") }
}

// === accept: looks at a slice without the new one
fn best(scores: &[i32]) -> i32 {
    let mut highest = scores[0];
    for score in scores {
        if *score > highest {
            highest = *score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    scores.push(new);
    let record = best(&scores[..scores.len() - 1]);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: changes nothing
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = best(scores);
    scores.push(new);
    if new > *record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: never adds the points
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = *best(scores);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: an equal number beats the record
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = *best(scores);
    scores.push(new);
    if new >= record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: puts the new points in front
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = *best(scores);
    scores.insert(0, new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: adds them twice
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = *best(scores);
    scores.push(new);
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: copies only the reference with a new &
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = &*best(scores);
    scores.push(new);
    if new > *record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") }
}

// === reject: makes the list longer and still holds on
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    scores.reserve(1);
    let record = best(scores);
    scores.push(new);
    if new > *record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") }
}

// === reject: sorts the list to find the record
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    scores.sort();
    let record = scores[scores.len() - 1];
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: takes the last number as the record
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = scores[scores.len() - 1];
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: names the new number as the record
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = *best(scores);
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {new}")
    }
}

// === reject: looks for the record in one byte
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let mut record = 0u8;
    for score in scores.iter() {
        if *score as u8 > record {
            record = *score as u8;
        }
    }
    let record = record as i32;
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: leaves out the last number
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let mut record = scores[0];
    for i in 0..scores.len() - 1 {
        if scores[i] > record {
            record = scores[i];
        }
    }
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: replaces the record
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = *best(scores);
    for i in 0..scores.len() {
        if scores[i] == record && new > record {
            scores[i] = new;
        }
    }
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}

// === reject: forgets to say the star once more
fn best(scores: &Vec<i32>) -> &i32 {
    let mut highest = &scores[0];
    for score in scores {
        if score > highest {
            highest = score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = best(scores);
    let text = if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    };
    scores.push(new);
    text
}

// === accept: add_score: copies the record
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: best gives a number
fn best(scores: &Vec<i32>) -> i32 { let mut highest = scores[0]; for score in scores { if *score > highest { highest = *score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = best(scores); scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: text first, then push
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = best(scores); let text = if new > *record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") }; scores.push(new); text }

// === accept: add_score: push in each branch
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = best(scores); if new > *record { let t = format!("{new} beats the record of {record}"); scores.push(new); t } else { let t = format!("{new}, the record stays {record}"); scores.push(new); t } }

// === accept: add_score: clone of the list
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let before = scores.clone(); let record = best(&before); scores.push(new); if new > *record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: push first, look at a part
fn best(scores: &[i32]) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {scores.push(new); let record = best(&scores[..scores.len() - 1]); if new > *record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: iter max
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *scores.iter().max().unwrap(); scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: position of the record
fn best(scores: &Vec<i32>) -> usize { let mut at = 0; for i in 1..scores.len() { if scores[i] > scores[at] { at = i; } } at }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let at = best(scores); scores.push(new); let record = scores[at]; if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: record + 0
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = best(scores) + 0; scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: clone of the number
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = best(scores).clone(); scores.push(new); return if record < new { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") }; }

// === reject: add_score: unchanged
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = best(scores); scores.push(new); if new > *record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: push first
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {scores.push(new); let record = *best(scores); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: does not push
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: pushes into a copy
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); let mut s = scores.clone(); s.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: pushes only a record
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); if new > record { scores.push(new); } if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: pushes only if no record
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); if new <= record { scores.push(new); } if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: equal beats too
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); scores.push(new); if new >= record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: the last number is the record
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = scores[scores.len() - 1]; scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: the first number is the record
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = scores[0]; scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: puts it at the front
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); scores.insert(0, new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: sorts to find it
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {scores.sort(); let record = scores[scores.len() - 1]; scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: sorts afterwards
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); scores.push(new); scores.sort(); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: shows the new record
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); scores.push(new); if new > record { format!("{new} beats the record of {new}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: best starts at position 1 and misses the first
fn best(scores: &Vec<i32>) -> i32 { let mut h = 0; for i in 1..scores.len() { if scores[i] > h { h = scores[i]; } } h }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = best(scores); scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: best misses the last
fn best(scores: &Vec<i32>) -> i32 { let mut h = scores[0]; for i in 0..scores.len() - 1 { if scores[i] > h { h = scores[i]; } } h }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = best(scores); scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: pops the record
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let mut c = scores.clone(); c.sort(); let record = c.pop().unwrap(); *scores = c; scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: new line at the end
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); scores.push(new); if new > record { format!("{new} beats the record of {record}\n") } else { format!("{new}, the record stays {record}\n") } }

// === reject: add_score: replaces the record
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); if new > record { scores.clear(); } scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: at most 999 numbers looked at
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *scores.iter().take(999).max().unwrap(); scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: record in a u8
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores) as u8 as i32; scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: pushes twice
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); scores.push(new); scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: takes the last one off and on
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {scores.push(new); let new = scores.pop().unwrap(); let record = *best(scores); scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: fold
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = scores.iter().fold(0, |a, b| a.max(*b)); scores.push(new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: to_string
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = best(scores).to_string(); let beaten = new > *best(scores); scores.push(new); if beaten { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: add_score: inner block
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let text = { let record = best(scores); if new > *record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }; scores.push(new); text }

// === accept: add_score: swap to the front and back
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let mut record = 0; for i in 0..scores.len() { if scores[i] > record { record = scores[i]; } } scores.insert(scores.len(), new); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: lost push with return
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); if new > record { return format!("{new} beats the record of {record}"); } scores.push(new); format!("{new}, the record stays {record}") }

// === reject: add_score: best before and after the same
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {scores.push(new); let record = *best(scores); if new >= record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: dedup
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); scores.push(new); scores.dedup(); if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === reject: add_score: overwrites the last
fn best(scores: &Vec<i32>) -> &i32 { let mut highest = &scores[0]; for score in scores { if score > highest { highest = score; } } highest }
pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {let record = *best(scores); let n = scores.len(); scores[n - 1] = new; if new > record { format!("{new} beats the record of {record}") } else { format!("{new}, the record stays {record}") } }

// === accept: return a number, whole answer
fn best(scores: &Vec<i32>) -> i32 {
    let mut highest = scores[0];
    for score in scores {
        if *score > highest {
            highest = *score;
        }
    }
    highest
}

pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = best(scores);
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}
