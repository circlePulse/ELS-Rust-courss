use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE).unwrap_or(task_tracker::tasks::TaskList::new());
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}
