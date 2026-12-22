pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let name = names[0].clone();
    &name
}
