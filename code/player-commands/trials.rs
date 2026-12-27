// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: one match on both
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    let name = name.as_str();
    if name != "stop" && name != "skip" && name != "volume" && name != "play" {
        return Err(format!("unknown command: {name}"));
    }
    if args.len() > 2 || (name == "stop" && args.len() > 1) {
        return Err(String::from("too many arguments"));
    }
    match (name, args.get(1)) {
        ("skip", None) => Ok(Command::Skip(1)),
        ("skip", Some(text)) => Ok(Command::Skip(number(text)?)),
        ("volume", None) => Err(String::from("volume needs a number")),
        ("volume", Some(text)) => match number(text)? {
            volume if volume > 100 => Err(format!("the volume goes up to 100, not {volume}")),
            volume => Ok(Command::Volume(volume)),
        },
        ("play", None) => Err(String::from("play needs a title")),
        ("play", Some(title)) => Ok(Command::Play(title.to_string())),
        _ => Ok(Command::Stop),
    }
}



fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === accept: slice patterns
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let words: Vec<&str> = args.iter().map(|a| a.as_str()).collect();
    let number = |text: &str| text.parse::<u32>().map_err(|_| format!("not a number: {text}"));
    match words[..] {
        [] => Err("no command".to_string()),
        ["stop"] => Ok(Command::Stop),
        ["skip"] => Ok(Command::Skip(1)),
        ["skip", n] => number(n).map(Command::Skip),
        ["volume"] => Err("volume needs a number".to_string()),
        ["volume", n] => match number(n)? {
            v @ 0..=100 => Ok(Command::Volume(v)),
            v => Err(format!("the volume goes up to 100, not {v}")),
        },
        ["play"] => Err("play needs a title".to_string()),
        ["play", title] => Ok(Command::Play(title.to_string())),
        ["stop" | "skip" | "volume" | "play", ..] => Err("too many arguments".to_string()),
        [other, ..] => Err(format!("unknown command: {other}")),
    }
}

// === accept: if and else
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    if args.is_empty() { return Err("no command".into()); }
    let too_many = Err("too many arguments".into());
    if args[0] == "stop" {
        if args.len() > 1 { return too_many; }
        return Ok(Command::Stop);
    }
    if args[0] == "skip" {
        if args.len() > 2 { return too_many; }
        if args.len() == 1 { return Ok(Command::Skip(1)); }
        return match args[1].parse() { Ok(n) => Ok(Command::Skip(n)), Err(_) => Err(format!("not a number: {}", args[1])) };
    }
    if args[0] == "volume" {
        if args.len() > 2 { return too_many; }
        if args.len() == 1 { return Err("volume needs a number".into()); }
        let Ok(n) = args[1].parse::<u32>() else { return Err(format!("not a number: {}", args[1])); };
        if n > 100 { return Err(format!("the volume goes up to 100, not {n}")); }
        return Ok(Command::Volume(n));
    }
    if args[0] == "play" {
        if args.len() > 2 { return too_many; }
        if args.len() == 1 { return Err("play needs a title".into()); }
        return Ok(Command::Play(args[1].clone()));
    }
    Err(format!("unknown command: {}", args[0]))
}

// === accept: a function for each command
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

type Answer = Result<Command, String>;
fn skip(n: Option<&String>) -> Answer { let Some(n) = n else { return Ok(Command::Skip(1)) }; Ok(Command::Skip(number(n)?)) }
fn volume(n: Option<&String>) -> Answer {
    let n = number(n.ok_or("volume needs a number".to_string())?)?;
    if n <= 100 { Ok(Command::Volume(n)) } else { Err(format!("the volume goes up to 100, not {n}")) }
}
fn play(title: Option<&String>) -> Answer { Ok(Command::Play(title.ok_or("play needs a title".to_string())?.clone())) }
pub fn parse_command(args: &[String]) -> Answer {
    let name = args.first().ok_or(String::from("no command"))?;
    let known = ["stop", "skip", "volume", "play"];
    if !known.contains(&name.as_str()) { return Err(format!("unknown command: {name}")); }
    if args.len() > if name == "stop" { 1 } else { 2 } { return Err(String::from("too many arguments")); }
    match name.as_str() { "stop" => Ok(Command::Stop), "skip" => skip(args.get(1)), "volume" => volume(args.get(1)), _ => play(args.get(1)) }
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === accept: an iterator over the arguments
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let mut args = args.iter();
    let name = args.next().ok_or("no command")?;
    let first = args.next();
    let more = args.next().is_some();
    let many = || Err("too many arguments".to_string());
    match name.as_str() {
        "stop" => if first.is_some() { many() } else { Ok(Command::Stop) },
        "skip" | "volume" | "play" if more => many(),
        "skip" => Ok(Command::Skip(first.map_or(Ok(1), |t| number(t))?)),
        "volume" => {
            let n = number(first.ok_or("volume needs a number")?)?;
            if n > 100 { Err(format!("the volume goes up to 100, not {n}")) } else { Ok(Command::Volume(n)) }
        }
        "play" => first.map(|t| Command::Play(t.clone())).ok_or("play needs a title".to_string()),
        _ => Err(format!("unknown command: {name}")),
    }
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === accept: more traits
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === accept: the variants in another order
#[derive(PartialEq, Debug)]
pub enum Command {
    Play(String),
    Volume(u32),
    Skip(u32),
    Stop,
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === accept: constants
const MOST: u32 = 100;

#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > MOST {
                return Err(format!("the volume goes up to {MOST}, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === accept: parses as a wider number
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    let wrong = Err(format!("not a number: {text}"));
    match text.parse::<u64>() {
        Ok(n) if n <= u32::MAX as u64 => Ok(n as u32),
        _ => wrong,
    }
}

// === accept: the default for skip with unwrap_or
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => {
            let one = String::from("1");
            let text = argument(args)?.unwrap_or(&one);
            Ok(Command::Skip(number(text)?))
        }
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === accept: a module for the command
mod command {
    #[derive(Debug, PartialEq)]
    pub enum Command { Stop, Skip(u32), Volume(u32), Play(String) }
}
pub use command::Command;
pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: skip without a number is 0
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(0)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: skip needs a number
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Err(String::from("skip needs a number")),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: 100 is too loud
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume >= 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: the volume is cut off at 100
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Ok(Command::Volume(100));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: a u8 for the volume
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let Ok(volume) = text.parse::<u8>() else { return Err(format!("not a number: {text}")); };
            let volume = volume as u32;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: ignores further arguments
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

fn argument(args: &[String]) -> Result<Option<&String>, String> {
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: stop ignores further arguments
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: joins the title
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            if args.len() > 2 { return Ok(Command::Play(args[1..].join(" "))); }
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: looks at the number before the count
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 && args[1].parse::<u32>().is_ok() {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: small and capital letters are the same
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.to_lowercase().as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: trims the command
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.trim() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: trims the number
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.replace(' ', "").parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: an empty title is missing
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            if title.is_empty() { return Err(String::from("play needs a title")); }
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: the error of parse
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(error) => Err(error.to_string()),
    }
}

// === reject: panics without a command
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let name = &args[0];
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: an unknown command with arguments
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    if args.len() > 2 { return Err(String::from("too many arguments")); }
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: expects the program first
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.get(1) else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

// === reject: a negative number is unknown
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("unknown command: {text}")),
    }
}

// === reject: volume checks the number before it counts the arguments
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    let most = match name.as_str() {
        "stop" => 1,
        "skip" | "volume" | "play" => 2,
        other => return Err(format!("unknown command: {other}")),
    };
    if name == "volume" && args.len() > 2 && args[1].parse::<u32>().is_err() {
        return Err(format!("not a number: {}", args[1]));
    }
    if args.len() > most {
        return Err(String::from("too many arguments"));
    }
    let Some(argument) = args.get(1) else {
        return match name.as_str() {
            "stop" => Ok(Command::Stop),
            "skip" => Ok(Command::Skip(1)),
            "volume" => Err(String::from("volume needs a number")),
            _ => Err(String::from("play needs a title")),
        };
    };
    if name == "play" {
        return Ok(Command::Play(argument.clone()));
    }
    let Ok(number) = argument.parse::<u32>() else {
        return Err(format!("not a number: {argument}"));
    };
    if name == "skip" {
        return Ok(Command::Skip(number));
    }
    if number > 100 {
        return Err(format!("the volume goes up to 100, not {number}"));
    }
    Ok(Command::Volume(number))
}
