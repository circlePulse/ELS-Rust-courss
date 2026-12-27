use exercise::suggest;

const COMMANDS: [&str; 5] = ["add", "list", "done", "remove", "help"];

fn check(word: &str, commands: &[&str], expected: Option<&str>) {
    let expected = expected.map(|command| command.to_string());
    assert_eq!(suggest(word, commands), expected, "suggest({word:?}, &{commands:?})");
}

#[test]
fn finds_a_command_with_one_mistake() {
    for (word, command) in [("lst", "list"), ("lisst", "list"), ("lost", "list"), ("ad", "add"), ("adds", "add"), ("odd", "add"), ("dome", "done"), ("remov", "remove"), ("elp", "help"), ("helps", "help")] {
        check(word, &COMMANDS, Some(command));
    }
}

#[test]
fn finds_a_command_with_two_mistakes() {
    for (word, command) in [("lsit", "list"), ("dnoe", "done"), ("li", "list"), ("a", "add"), ("remoev", "remove"), ("removed!", "remove"), ("shelps", "help"), ("rmove!", "remove")] {
        check(word, &COMMANDS, Some(command));
    }
}

#[test]
fn a_distance_of_3_is_too_large() {
    for word in ["remember", "moving", "l", "dnoo", "listing", "copy", "LIST", "Lst!", "add rope", ""] {
        check(word, &COMMANDS, None);
    }
}

#[test]
fn a_correct_word_is_the_closest() {
    for command in COMMANDS {
        check(command, &COMMANDS, Some(command));
    }
    check("done", &["dome", "dune", "done", "one"], Some("done"));
}

#[test]
fn the_closest_command_wins() {
    check("star", &["stop", "start", "status"], Some("start"));
    check("stap", &["start", "stay up", "stop"], Some("stop"));
    check("paus", &["past", "pause", "pass it"], Some("pause"));
    check("paus", &["plays", "push", "pause"], Some("pause"));
    check("plax", &["pay", "play", "flax seed"], Some("play"));
}

#[test]
fn the_first_one_wins_if_two_are_equally_close() {
    check("sta", &["star", "stay", "stab"], Some("star"));
    check("sta", &["stay", "stab", "star"], Some("stay"));
    check("sabe", &["load", "safe", "save"], Some("safe"));
    check("abcd", &["ab", "cd", "abcdef"], Some("ab"));
    check("ab", &["abc", "a"], Some("abc"));
}

#[test]
fn an_empty_list_has_no_suggestion() {
    check("list", &[], None);
    check("", &[], None);
}

#[test]
fn counts_characters_and_not_bytes() {
    check("aou", &["äöu"], Some("äöu"));
    check("öffnen", &["offnen"], Some("offnen"));
    check("ééx", &["aa"], None);
    check("", &["é"], Some("é"));
}
