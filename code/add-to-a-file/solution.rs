use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                String::new()
            } else {
                return Err(error);
            }
        }
    };
    text.push_str(line);
    text.push('\n');
    fs::write(path, text)
}

pub fn copy_without_empty_lines(from: &str, to: &str) -> io::Result<usize> {
    let text = fs::read_to_string(from)?;
    let mut result = String::new();
    let mut removed = 0;
    for line in text.lines() {
        if line.is_empty() {
            removed += 1;
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    fs::write(to, result)?;
    Ok(removed)
}
