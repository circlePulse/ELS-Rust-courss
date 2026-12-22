pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    scores[scores.len() - 1] - start
}
