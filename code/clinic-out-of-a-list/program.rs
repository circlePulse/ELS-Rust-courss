fn main() {
    let mut shelf = vec![
        String::from("Emma"),
        String::from("Dune"),
        String::from("Nana"),
    ];
    let book = shelf.remove(0);
    println!("{book}");
    drop(book);
    println!("{shelf:?}");
}
