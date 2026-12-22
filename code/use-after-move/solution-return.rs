pub fn receipt(customer: String) -> String {
    let (top, customer) = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> (String, String) {
    (format!("*** {name} ***"), name)
}
