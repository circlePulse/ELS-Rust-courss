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
