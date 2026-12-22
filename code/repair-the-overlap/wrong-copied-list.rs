pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    let mut longer = scores.clone();
    longer.push(start);
    *leader - start
}
