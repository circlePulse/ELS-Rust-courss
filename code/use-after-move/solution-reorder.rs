pub fn receipt(customer: String) -> String {
    let bottom = format!("Paid by {customer}");
    let top = banner(customer);
    format!("{top}\n{bottom}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
