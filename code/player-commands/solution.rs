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
        Err(_) => Err(format!("not a number: {text}")),
    }
}
