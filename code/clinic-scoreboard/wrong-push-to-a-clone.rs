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
    let mut longer = scores.clone();
    longer.push(new);
    if new > *record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}
