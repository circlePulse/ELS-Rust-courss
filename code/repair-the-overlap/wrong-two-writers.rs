pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &mut scores[0];
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}
