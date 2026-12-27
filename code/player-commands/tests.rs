use exercise::{parse_command, Command};

/// Calls `parse_command` with these arguments, as strings that it can own.
fn command(args: &[&str]) -> Result<Command, String> {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    parse_command(&args)
}

fn error(message: &str) -> Result<Command, String> {
    Err(message.to_string())
}

#[test]
fn parse_command_stop() {
    assert_eq!(command(&["stop"]), Ok(Command::Stop), "stop");
}

#[test]
fn parse_command_skip() {
    assert_eq!(command(&["skip"]), Ok(Command::Skip(1)), "skip");
    for n in [0, 1, 2, 3, 12, 100, 101, 255, 256, 65_536, u32::MAX] {
        assert_eq!(command(&["skip", &n.to_string()]), Ok(Command::Skip(n)), "skip {n}");
    }
}

#[test]
fn parse_command_volume() {
    for n in 0..=100 {
        assert_eq!(command(&["volume", &n.to_string()]), Ok(Command::Volume(n)), "volume {n}");
    }
    for n in [101, 102, 120, 200, 255, 256, 257, 356, 1000, 65_536, u32::MAX] {
        assert_eq!(command(&["volume", &n.to_string()]), error(&format!("the volume goes up to 100, not {n}")), "volume {n}");
    }
    assert_eq!(command(&["volume"]), error("volume needs a number"), "volume");
}

#[test]
fn parse_command_play() {
    for title in ["Harbour Lights", "Yesterday", "99", "", " ", "Für Elise", "stop", "a \"b\" c", "two\nlines", "{title}"] {
        assert_eq!(command(&["play", title]), Ok(Command::Play(title.to_string())), "play {title:?}");
    }
    assert_eq!(command(&["play"]), error("play needs a title"), "play");
}

#[test]
fn parse_command_needs_numbers() {
    for text in ["loud", "", "-1", "1.5", "4294967296", "4 0", "3x", "ten", "{}"] {
        for name in ["skip", "volume"] {
            assert_eq!(command(&[name, text]), error(&format!("not a number: {text}")), "{name} {text:?}");
        }
    }
}

#[test]
fn parse_command_refuses_too_many_arguments() {
    for args in [
        vec!["stop", "now"], vec!["stop", "1", "2"], vec!["stop", ""], vec!["skip", "3", "4"], vec!["skip", "three", "songs"], vec!["volume", "40", "50"], vec!["volume", "loud", "3"], vec!["volume", "120", "0"],
        vec!["play", "Harbour", "Lights"], vec!["play", "a", "b", "c", "d"],
    ] {
        assert_eq!(command(&args), error("too many arguments"), "{args:?}");
    }
}

#[test]
fn parse_command_needs_a_command_that_exists() {
    assert_eq!(command(&[]), error("no command"), "no arguments");
    for args in [vec!["jump"], vec!["jump", "3"], vec!["jump", "a", "b"], vec!["Stop"], vec!["PLAY", "Yesterday"], vec!["stop "], vec!["sto"], vec!["stops"], vec![""], vec!["40"], vec!["{x}"]] {
        assert_eq!(command(&args), error(&format!("unknown command: {}", args[0])), "{args:?}");
    }
}
