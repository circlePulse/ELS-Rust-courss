// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: run returns the text
use std::{env, io, process};
fn run(currency: &str) -> Result<String, String> {
    let mut sum = 0;
    let mut number = 0;
    for line in io::stdin().lines() {
        number += 1;
        let line = match line { Ok(line) => line, Err(error) => return Err(error.to_string()) };
        let text = line.trim();
        if text == "" { continue; }
        let Ok(n) = text.parse::<u32>() else { return Err(format!("line {number}: not a number: {text}")); };
        sum += n;
    }
    Ok(format!("total: {sum} {currency}"))
}
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 { eprintln!("Which currency?"); process::exit(2); }
    if args.len() > 2 { eprintln!("Only one currency, please."); process::exit(2); }
    match run(&args[1]) {
        Ok(text) => println!("{text}"),
        Err(text) => { eprintln!("{text}"); process::exit(1); }
    }
}

// === accept: ExitCode
use std::process::ExitCode;
fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(currency), None) = (args.next(), args.next()) else { eprintln!("usage"); return ExitCode::from(2); };
    let text = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut sum = 0u32;
    for (i, line) in text.lines().map(str::trim).enumerate().filter(|(_, l)| !l.is_empty()) {
        match line.parse::<u32>() {
            Ok(n) => sum += n,
            Err(_) => { eprintln!("line {}: not a number: {line}", i + 1); return ExitCode::FAILURE; }
        }
    }
    println!("total: {sum} {currency}");
    ExitCode::SUCCESS
}

// === accept: an error type
use std::{env, fmt, io, process};
enum MachineError { Usage, Line(usize, String), Io(io::Error) }
impl From<io::Error> for MachineError { fn from(e: io::Error) -> Self { MachineError::Io(e) } }
impl fmt::Display for MachineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MachineError::Usage => write!(f, "usage: adding_machine CURRENCY"),
            MachineError::Line(n, t) => write!(f, "line {n}: not a number: {t}"),
            MachineError::Io(e) => write!(f, "{e}"),
        }
    }
}
fn run() -> Result<(), MachineError> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 { return Err(MachineError::Usage); }
    let mut sum = 0;
    for (i, line) in io::stdin().lines().enumerate() {
        let line = line?;
        let text = line.trim();
        if text.is_empty() { continue; }
        let Ok(n) = text.parse::<u32>() else { return Err(MachineError::Line(i + 1, text.to_string())); };
        sum += n;
    }
    println!("total: {sum} {}", args[1]);
    Ok(())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        process::exit(match error { MachineError::Usage => 2, _ => 1 });
    }
}

// === accept: exits in the loop
use std::{env, io, process};
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 { eprintln!("one argument, please"); process::exit(2); }
    let mut sum = 0;
    let mut line_number = 1;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if !text.is_empty() {
            match text.parse::<u32>() {
                Ok(n) => sum += n,
                Err(_) => { eprintln!("line {line_number}: not a number: {text}"); process::exit(1); }
            }
        }
        line_number += 1;
    }
    println!("total: {sum} {}", args[1]);
}

// === accept: two functions and a list
use std::{env, io, process};
fn read() -> Vec<String> { io::stdin().lines().map(|l| l.unwrap_or_default()).collect() }
fn sum(lines: &[String]) -> Result<u32, String> {
    let mut sum = 0;
    for i in 0..lines.len() {
        let text = lines[i].trim();
        if text.is_empty() { continue; }
        sum += text.parse::<u32>().map_err(|_| format!("line {}: not a number: {}", i + 1, text))?;
    }
    Ok(sum)
}
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let [currency] = &args[..] else { eprintln!("usage: adding_machine CURRENCY"); process::exit(2) };
    match sum(&read()) { Ok(sum) => println!("total: {sum} {currency}"), Err(e) => { eprintln!("{e}"); process::exit(1) } }
}

// === accept: reads everything before it looks at the arguments
use std::{env, io, process};
fn main() {
    let lines: Vec<String> = io::stdin().lines().map(|l| l.unwrap()).collect();
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 { eprintln!("The program needs one argument, the currency."); process::exit(2); }
    let mut sum = 0;
    let mut error = String::new();
    for (i, line) in lines.iter().enumerate() {
        let line = line.trim();
        if line.is_empty() || !error.is_empty() { continue; }
        match line.parse::<u32>() { Ok(n) => sum += n, Err(_) => error = format!("line {}: not a number: {line}", i + 1) }
    }
    if error.is_empty() { println!("total: {sum} {}", args[1]); } else { eprintln!("{error}"); process::exit(1); }
}

// === accept: a match on the number of arguments
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.len() {
        1 => { eprintln!("too few arguments"); process::exit(2); }
        2 => {}
        _ => { eprintln!("too many arguments"); process::exit(2); }
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === accept: the sum as a u64
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u64, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount as u64,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === accept: print and eprint without a newline
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => print!("total: {sum} {}", args[1]),
        Err(error) => {
            eprint!("{error}");
            process::exit(1);
        }
    }
}

// === accept: a longer message for the arguments
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("adding_machine adds numbers");
        eprintln!();
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === accept: adds checked
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum = u32::checked_add(sum, amount).unwrap(),
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: counts from 0
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: empty lines don't count
use std::{env, io, process};
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 { eprintln!("one argument, please"); process::exit(2); }
    let mut sum = 0;
    let mut number = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() { continue; }
        number += 1;
        match text.parse::<u32>() {
            Ok(n) => sum += n,
            Err(_) => { eprintln!("line {number}: not a number: {text}"); process::exit(1); }
        }
    }
    println!("total: {sum} {}", args[1]);
}

// === reject: prints the message on the standard output
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            println!("{error}");
            process::exit(1);
        }
    }
}

// === reject: the exit code 0
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
        }
    }
}

// === reject: the exit code 1 for the arguments
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(1);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: the exit code 2 for a wrong line
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(2);
        }
    }
}

// === reject: main returns the error
use std::{env, io, process};
fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 { eprintln!("one argument, please"); process::exit(2); }
    let mut sum = 0;
    for (i, line) in io::stdin().lines().enumerate() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() { continue; }
        let Ok(n) = text.parse::<u32>() else { return Err(format!("line {}: not a number: {text}", i + 1)); };
        sum += n;
    }
    println!("total: {sum} {}", args[1]);
    Ok(())
}

// === reject: skips wrong lines
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => eprintln!("line {number}: not a number: {text}"),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: prints the sum up to the mistake
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => {
                println!("total: {sum} EUR");
                return Err(format!("line {number}: not a number: {text}"));
            }
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: accepts a second argument
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: takes a missing currency as EUR
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args.get(1).map_or("EUR", |c| c.as_str())),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: accepts negative numbers
use std::env;
use std::io;
use std::process;

fn sum() -> Result<i64, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<i64>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: shows the line with its spaces
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {line}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: the message of parse
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(error) => return Err(format!("line {number}: {error}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: no message for the arguments
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: panics for a wrong line
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => panic!("line {number}: not a number: {text}"),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

// === reject: reports every wrong line
use std::{env, io, process};
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 { eprintln!("one argument, please"); process::exit(2); }
    let mut sum = 0;
    let mut wrong = false;
    for (i, line) in io::stdin().lines().enumerate() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() { continue; }
        match text.parse::<u32>() { Ok(n) => sum += n, Err(_) => { eprintln!("line {}: not a number: {text}", i + 1); wrong = true; } }
    }
    if wrong { process::exit(1); }
    println!("total: {sum} {}", args[1]);
}

// === reject: an empty currency is missing
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        let Ok(amount) = text.parse::<u32>() else {
            return Err(format!("line {}: not a number: {text}", index + 1));
        };
        sum += amount;
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 || args[1].is_empty() {
        eprintln!("please give one currency");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}
