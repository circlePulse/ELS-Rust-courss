pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
