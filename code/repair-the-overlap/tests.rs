use exercise::add_player;

#[test]
fn the_new_player_goes_to_the_end() {
    let mut scores = vec![41, 25];
    add_player(&mut scores);
    assert_eq!(scores, [41, 25, 20], "[41, 25] after add_player");
}

#[test]
fn it_says_how_far_ahead_the_leader_is() {
    assert_eq!(add_player(&mut vec![41, 25]), 21, "the result of add_player for [41, 25]");
    assert_eq!(add_player(&mut vec![10]), 5, "the result of add_player for [10]");
    assert_eq!(add_player(&mut vec![0, 0]), 0, "the result of add_player for [0, 0]");
}

#[test]
fn works_for_every_leader() {
    for leader in 0..=1000 {
        for others in [vec![], vec![leader], vec![leader / 3, 0], vec![leader, leader / 2, 0]] {
            let before = [vec![leader], others].concat();
            let mut scores = before.clone();
            let ahead = add_player(&mut scores);
            assert_eq!(ahead, leader - leader / 2, "the result of add_player for {before:?}");
            assert_eq!(scores, [before.clone(), vec![leader / 2]].concat(), "{before:?} after add_player");
        }
    }
}

#[test]
fn works_for_every_number_of_players() {
    for players in (1..=320).chain([999, 1000]) {
        let before: Vec<i32> = (0..players).map(|i| 1000 - i).collect();
        let mut scores = before.clone();
        let ahead = add_player(&mut scores);
        assert_eq!(ahead, 500, "the result of add_player for {players} players with a leader at 1000");
        assert_eq!(scores.len(), before.len() + 1, "the number of players after add_player, with {players} before");
        assert_eq!(scores[..before.len()], before, "the scores of the {players} players who were there before");
        assert_eq!(scores[before.len()], 500, "the score of the new player, with {players} players before");
    }
}

#[test]
fn several_players_can_join() {
    let mut scores = vec![99];
    for joined in 1..=300 {
        assert_eq!(add_player(&mut scores), 50, "the result of add_player number {joined} on the same list, with a leader at 99");
        assert_eq!(scores.len(), joined + 1, "the number of players after {joined} have joined one leader");
        assert_eq!(scores[joined], 49, "the score of new player number {joined}, with a leader at 99");
    }
    assert_eq!(scores[0], 99, "the score of the leader after 300 players have joined");
}
