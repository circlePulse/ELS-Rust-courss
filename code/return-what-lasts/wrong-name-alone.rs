pub fn label(name: &String, number: i32) -> &String {
    println!("{number}. {name}");
    name
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}
