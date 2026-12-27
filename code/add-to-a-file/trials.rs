// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: a guard
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let old = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    fs::write(path, format!("{old}{line}\n"))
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

// === accept: append with OpenOptions
use std::fs;
use std::io;

use std::fs::OpenOptions;
use std::io::Write;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().append(true).create(true).open(path)?;
    writeln!(file, "{line}")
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

// === accept: exists first
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    if !fs::exists(path)? {
        return fs::write(path, line.to_string() + "\n");
    }
    let text = fs::read_to_string(path)?;
    fs::write(path, text + line + "\n")?;
    Ok(())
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

// === accept: a match on the kind
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let result = fs::read_to_string(path);
    let mut text = String::new();
    match result {
        Ok(old) => text.push_str(&old),
        Err(error) => match error.kind() {
            io::ErrorKind::NotFound => {}
            _ => return Err(error),
        },
    }
    text += line;
    text += "\n";
    fs::write(path, &text)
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

// === accept: bytes
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> Result<(), io::Error> {
    let mut bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                return Err(error);
            }
            Vec::new()
        }
    };
    bytes.extend_from_slice(line.as_bytes());
    bytes.push(b'\n');
    fs::write(path, bytes)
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

// === accept: a list of lines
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
    let mut kept = Vec::new();
    let mut all = 0;
    for line in text.lines() {
        all += 1;
        if line != "" {
            kept.push(line);
        }
    }
    let mut result = String::new();
    for line in &kept {
        result = result + line + "\n";
    }
    fs::write(to, result)?;
    Ok(all - kept.len())
}

// === accept: iterators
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
    let (empty, kept): (Vec<&str>, Vec<&str>) = text.lines().partition(|line| line.is_empty());
    let result: String = kept.iter().map(|line| format!("{line}\n")).collect();
    fs::write(to, result).map(|()| empty.len())
}

// === accept: matches instead of ?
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
    let text = match fs::read_to_string(from) {
        Ok(text) => text,
        Err(error) => return Err(error),
    };
    let mut result = String::new();
    let mut removed = 0;
    for line in text.lines() {
        if line.len() > 0 {
            result += &format!("{line}\n");
            continue;
        }
        removed += 1;
    }
    match fs::write(to, result) {
        Ok(()) => Ok(removed),
        Err(error) => Err(error),
    }
}

// === accept: uses add_line's idea in a file handle
use std::fs;
use std::io;

use std::io::Write;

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
    let mut file = fs::File::create(to)?;
    let mut removed = 0;
    for line in text.lines() {
        if line.is_empty() {
            removed += 1;
        } else {
            writeln!(file, "{line}")?;
        }
    }
    Ok(removed)
}

// === accept: let else for the kind
use std::fs;
use std::io;

fn old_text(path: &str) -> io::Result<String> {
    match fs::read_to_string(path) {
        Err(error) => {
            if let io::ErrorKind::NotFound = error.kind() { Ok(String::new()) } else { Err(error) }
        }
        other => other,
    }
}

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut text = old_text(path)?;
    text.push_str(line);
    text.push_str("\n");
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

// === reject: every error is an empty file
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut text = fs::read_to_string(path).unwrap_or(String::new());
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

// === reject: a missing file is an error
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut text = fs::read_to_string(path)?;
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

// === reject: replaces the file
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    fs::write(path, format!("{line}\n"))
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

// === reject: no newline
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

// === reject: the newline goes first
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
    text.push('\n');
    text.push_str(line);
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

// === reject: adds at the start
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                String::new()
            } else {
                return Err(error);
            }
        }
    };
    fs::write(path, format!("{line}\n{text}"))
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

// === reject: ignores the error of write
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
    let _ = fs::write(path, text);
    Ok(())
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

// === reject: swallows other errors
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                String::new()
            } else {
                return Ok(());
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

// === reject: spaces count as empty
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
        if line.trim().is_empty() {
            removed += 1;
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    fs::write(to, result)?;
    Ok(removed)
}

// === reject: trims the lines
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
            result.push_str(line.trim());
            result.push('\n');
        }
    }
    fs::write(to, result)?;
    Ok(removed)
}

// === reject: returns the lines that are left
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
        } else {
            removed += 1;
            result.push_str(line);
            result.push('\n');
        }
    }
    fs::write(to, result)?;
    Ok(removed)
}

// === reject: writes before it reads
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
    fs::write(to, "")?;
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

// === reject: changes the original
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
    fs::write(from, &result)?;
    fs::write(to, result)?;
    Ok(removed)
}

// === reject: a missing file is an empty one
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
    let text = fs::read_to_string(from).unwrap_or_default();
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

// === reject: ignores the error of the second file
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
    let _ = fs::write(to, result);
    Ok(removed)
}
