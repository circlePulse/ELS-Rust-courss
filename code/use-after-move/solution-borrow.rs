pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}
