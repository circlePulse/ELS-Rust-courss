pub fn add_score(scores: &mut Vec<i32>, new: i32) -> String {
    let record = scores[0];
    scores.push(new);
    if new > record {
        format!("{new} beats the record of {record}")
    } else {
        format!("{new}, the record stays {record}")
    }
}
