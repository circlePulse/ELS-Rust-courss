// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: clones the number behind the reference
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0].clone();
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: follows the reference with a star at once
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = *&scores[0];
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: copies through a second variable
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let place = &scores[0];
    let leader = *place;
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: keeps the difference in a tuple
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let (start, ahead) = (*leader / 2, *leader - *leader / 2);
    scores.push(start);
    return ahead;
}

// === accept: borrows a second time after the push
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    scores.push(start);
    let leader = &scores[0];
    *leader - start
}

// === accept: puts the first loan in a block
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = {
        let leader = &scores[0];
        *leader / 2
    };
    scores.push(start);
    scores[0] - start
}

// === accept: reads the new player from the end
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    scores.push(scores[0] / 2);
    scores[0] - scores[scores.len() - 1]
}

// === accept: asks a helper that only looks
fn half(scores: &Vec<i32>) -> i32 {
    scores[0] / 2
}

pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = half(scores);
    scores.push(start);
    scores[0] - start
}

// === accept: halves with a shift and rounds the rest up
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    scores.push(leader >> 1);
    (leader + 1) / 2
}

// === accept: works on a clone and replaces the list
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let mut longer = scores.clone();
    longer.push(leader / 2);
    *scores = longer;
    leader - leader / 2
}

// === accept: inserts at the last position
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let end = scores.len();
    scores.insert(end, leader / 2);
    leader - leader / 2
}

// === accept: grows the list and then sets the last number
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.resize(scores.len() + 1, 0);
    if let Some(last) = scores.last_mut() {
        *last = start;
    }
    scores[0] - start
}

// === accept: looks for the highest number, which is the leader's
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let mut leader = 0;
    for score in scores.iter() {
        if *score > leader {
            leader = *score;
        }
    }
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === reject: changes nothing in the start
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}

// === reject: clones the reference and not the number
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let place = &scores[0];
    let leader = place;
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}

// === reject: rounds up
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = (leader + 1) / 2;
    scores.push(start);
    leader - start
}

// === reject: gives all points of the leader
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    scores.push(leader);
    leader - leader / 2
}

// === reject: starts the new player at 0
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(0);
    leader - start
}

// === reject: puts the new player in front
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.insert(0, start);
    leader - start
}

// === reject: puts the new player in second place
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.insert(1, start);
    leader - start
}

// === reject: replaces the last player
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    let last = scores.len() - 1;
    scores[last] = start;
    leader - start
}

// === reject: adds the player twice
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    scores.push(start);
    leader - start
}

// === reject: takes the points away from the leader
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores[0] -= start;
    scores.push(start);
    scores[0]
}

// === reject: takes the difference the wrong way round
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    start - leader
}

// === reject: gives back the leader's points
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    scores.push(leader / 2);
    leader
}

// === reject: uses the player who was last as the leader
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[scores.len() - 1];
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === reject: makes a new list with the same name
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    let mut scores = scores.clone();
    scores.push(start);
    leader - start
}

// === reject: always gives back 21
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    21
}

// === reject: needs a second player
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let second = scores[1];
    println!("{second}");
    scores.push(leader / 2);
    leader - leader / 2
}

// === reject: stops at 255 players
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    if scores.len() < 255 {
        scores.push(leader / 2);
    }
    leader - leader / 2
}

// === reject: calculates in one byte
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0] as u8;
    scores.push((leader / 2) as i32);
    (leader - leader / 2) as i32
}

// === reject: sorts the list afterwards
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    scores.sort_by(|a, b| b.cmp(a));
    leader - start
}

// === reject: borrows the whole list instead
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let all = &*scores;
    let start = all[0] / 2;
    scores.push(start);
    all[0] - start
}

// === reject: forgets the star
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = leader / 2;
    let ahead: i32 = leader;
    scores.push(start);
    ahead - start
}

// === reject: lends the list to be read only
pub fn add_player(scores: &Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    leader - start
}
