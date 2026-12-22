pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
