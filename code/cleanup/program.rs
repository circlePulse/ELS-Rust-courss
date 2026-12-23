fn main() {
    let outer = String::from("sea");
    {
        let inner = String::from("sky");
        println!("{inner}");
    }
    println!("{outer}");
}
