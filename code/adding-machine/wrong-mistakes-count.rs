use std::env;
use std::io;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    let mut sum = 0;
    let mut number = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        number += 1;
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => {
                eprintln!("line {number}: not a number: {text}");
                process::exit(1);
            }
        }
    }
    println!("total: {sum} {}", args[1]);
}
