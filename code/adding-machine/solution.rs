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
            process::exit(1);
        }
    }
}
