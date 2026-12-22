pub fn label(name: &String, number: i32) -> &String {
    let text = format!("{number}. {name}");
    &text
}

pub fn first(names: &Vec<String>) -> &String {
    let name = names[0].clone();
    &name
}
