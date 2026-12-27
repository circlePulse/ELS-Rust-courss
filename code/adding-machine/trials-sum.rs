// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a match for each line
use std::{env, io};
fn main() {
    let args: Vec<String> = env::args().collect();
    let Some(currency) = args.get(1) else { return };
    let mut sum: u32 = 0;
    for line in io::stdin().lines() {
        match line {
            Ok(text) => match text.trim().parse::<u32>() { Ok(n) => sum += n, Err(_) => {} },
            Err(error) => panic!("{error}"),
        }
    }
    println!("total: {sum} {currency}");
}

// === accept: all at once with read_to_string
fn main() {
    let text = std::io::read_to_string(std::io::stdin()).unwrap();
    let currency = std::env::args().nth(1).unwrap();
    let sum: u32 = text.split_whitespace().map(|n| n.parse::<u32>().unwrap()).sum();
    println!("total: {sum} {currency}");
}

// === accept: read_line in a loop
use std::io;
fn main() {
    let mut sum = 0u64;
    loop {
        let mut line = String::new();
        if io::stdin().read_line(&mut line).unwrap() == 0 { break; }
        if line.trim().is_empty() { continue; }
        sum += line.trim().parse::<u64>().unwrap();
    }
    println!("total: {} {}", sum, std::env::args().last().unwrap());
}

// === accept: main returns a Result
use std::io;
fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line?;
        if let Ok(n) = line.trim().parse::<u32>() { sum += n; }
    }
    println!("total: {sum} {}", args[1]);
    Ok(())
}

// === accept: collects the numbers first
use std::{env, io};
fn numbers() -> Vec<u32> {
    let mut list = Vec::new();
    for line in io::stdin().lines() {
        let line = line.unwrap();
        if !line.trim().is_empty() { list.push(line.trim().parse().unwrap()); }
    }
    list
}
fn main() {
    let args: Vec<String> = env::args().collect();
    println!("total: {} {}", numbers().iter().sum::<u32>(), args[1]);
}

// === accept: a string that grows
use std::{env, io};
fn main() {
    let args: Vec<String> = env::args().collect();
    let mut out = String::from("total: ");
    let mut sum = 0_u32;
    for line in io::stdin().lines().map(|l| l.unwrap()) { sum += line.trim().parse::<u32>().unwrap_or(0); }
    out.push_str(&sum.to_string());
    out.push(' ');
    out.push_str(&args[1]);
    println!("{out}");
}

// === accept: print without a newline
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    print!("total: {sum} {}", args[1]);
}

// === accept: two functions
use std::{env, io};
fn amount(line: &str) -> u32 { let t = line.trim(); if t.is_empty() { 0 } else { t.parse().expect("a whole number") } }
fn main() {
    let mut sum = 0;
    for line in io::stdin().lines() { sum += amount(&line.expect("a line")); }
    let args: Vec<String> = env::args().collect();
    println!("total: {sum} {}", args[1]);
}

// === accept: the sum as an i64
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum: i64 = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<i64>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}

// === accept: the message on the standard error is allowed
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    eprintln!("Type the amounts, one in each line.");
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}

// === accept: handles mistakes already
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

// === reject: counts the lines
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        let _n: u32 = text.parse().unwrap();
        sum += 1;
    }
    println!("total: {sum} {}", args[1]);
}

// === reject: stops at an empty line
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            break;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}

// === reject: panics at an empty line
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}

// === reject: does not trim
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.as_str();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}

// === reject: prints a prompt
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("Type the amounts:");
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}

// === reject: prints the sum after every line
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
        println!("total: {sum} {}", args[1]);
    }
    println!("total: {sum} {}", args[1]);
}

// === reject: always EUR
use std::io;

fn main() {
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} EUR");
}

// === reject: prints the program instead of the currency
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[0]);
}

// === reject: the currency first
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {} {sum}", args[1]);
}

// === reject: a u16
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u16>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}

// === reject: only the last amount
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    let _ = sum;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum = text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}

// === reject: nothing for an empty input
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    if sum > 0 {
        println!("total: {sum} {}", args[1]);
    }
}

// === reject: the largest amount
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum = sum.max(text.parse::<u32>().unwrap());
    }
    println!("total: {sum} {}", args[1]);
}

// === reject: writes to the standard error
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    eprintln!("total: {sum} {}", args[1]);
}

// === reject: a newline before the currency
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum}\n{}", args[1]);
}

// === reject: an f32 as the sum
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0.0f32;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<f32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}
