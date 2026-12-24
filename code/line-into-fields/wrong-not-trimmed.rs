pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.to_string());
    }
    fields
}
