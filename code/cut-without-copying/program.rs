fn main() {
    let line = String::from("  tide ");
    let clean = line.trim();
    let loud = clean.to_uppercase();
    println!("{line} {clean} {loud}");
}
