// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: if and else
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = vec![];
    for &name in names {
        if name == "trim" {
            filters.push(Box::new(Trim));
        } else if name == "lowercase" {
            filters.push(Box::new(Lowercase));
        } else if name == "no-commas" {
            filters.push(Box::new(Replace { from: ",".to_string(), to: "".to_string() }));
        } else {
            return Err(format!("unknown filter: {name}"));
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === accept: a function for one name
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

fn filter(name: &str) -> Result<Box<dyn Filter>, String> {
    match name {
        "trim" => Ok(Box::new(Trim)),
        "lowercase" => Ok(Box::new(Lowercase)),
        "no-commas" => Ok(Box::new(Replace { from: String::from(","), to: String::new() })),
        _ => Err(format!("unknown filter: {name}")),
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters = Vec::new();
    for name in names {
        filters.push(filter(name)?);
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === accept: collect
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    names
        .iter()
        .map(|name| -> Result<Box<dyn Filter>, String> {
            match *name {
                "trim" => Ok(Box::new(Trim)),
                "lowercase" => Ok(Box::new(Lowercase)),
                "no-commas" => Ok(Box::new(Replace { from: String::from(","), to: String::new() })),
                other => Err(format!("unknown filter: {other}")),
            }
        })
        .collect()
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === accept: the type of the box on a variable
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters = Vec::new();
    for name in names {
        let filter: Box<dyn Filter> = match *name {
            "trim" => Box::new(Trim),
            "lowercase" => Box::new(Lowercase),
            "no-commas" => Box::new(Replace { from: String::from(","), to: String::new() }),
            _ => return Err(format!("unknown filter: {name}")),
        };
        filters.push(filter);
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === accept: one more filter for the commas
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

struct NoCommas;

impl Filter for NoCommas {
    fn apply(&self, text: &str) -> String {
        let mut result = String::new();
        for c in text.chars() {
            if c != ',' {
                result.push(c);
            }
        }
        result
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(NoCommas)),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === accept: fold
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    filters.iter().fold(text.to_string(), |text, filter| filter.apply(&text))
}

// === accept: shadowing in run
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut text = String::from(text);
    for i in 0..filters.len() {
        text = filters[i].apply(&text);
    }
    text
}

// === accept: recursion in run
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    if filters.is_empty() {
        return text.to_string();
    }
    run(&filters[1..], &filters[0].apply(text))
}

// === accept: replace with split
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        let mut result = String::new();
        for (i, part) in text.split(&self.from).enumerate() {
            if i > 0 {
                result.push_str(&self.to);
            }
            result.push_str(part);
        }
        result
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === accept: derives on the types
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === accept: checks all names first
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    for name in names {
        if !["trim", "lowercase", "no-commas"].contains(name) {
            return Err(String::from("unknown filter: ") + name);
        }
    }
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        filters.push(match *name {
            "trim" => Box::new(Trim),
            "lowercase" => Box::new(Lowercase),
            _ => Box::new(Replace { from: String::from(","), to: String::new() }),
        });
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: every filter gets the first text
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(text);
    }
    result
}

// === reject: the last filter first
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters.iter().rev() {
        result = filter.apply(&result);
    }
    result
}

// === reject: only the first filter
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        return filter.apply(&result);
    }
    result
}

// === reject: unknown names are left out
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            _ => {}
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: an unknown name ends the list
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            _ => break,
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: the message without the name
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            _ => return Err(String::from("unknown filter")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: ignores capital letters in the names
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match name.to_lowercase().as_str() {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: the last unknown name
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    let mut error = None;
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => error = Some(format!("unknown filter: {other}")),
        }
    }
    match error {
        Some(error) => Err(error),
        None => Ok(filters),
    }
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: each filter only once
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for (i, name) in names.iter().enumerate() {
        if names[..i].contains(name) {
            continue;
        }
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: sorted names
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    let mut names = names.to_vec();
    names.sort();
    for name in &names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: replaces only the first one
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replacen(&self.from, &self.to, 1)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: trims only the start
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim_start().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: lower case only for ASCII
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_ascii_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: a space for each comma
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::from(" "),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

// === reject: an enum instead of a trait
pub enum Filter {
    Trim,
    Lowercase,
    Replace { from: String, to: String },
}

pub fn run(filters: &[Filter], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = match filter {
            Filter::Trim => result.trim().to_string(),
            Filter::Lowercase => result.to_lowercase(),
            Filter::Replace { from, to } => result.replace(from, to),
        };
    }
    result
}

// === accept: types with empty braces
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim {}

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase {}

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim {})),
            "lowercase" => filters.push(Box::new(Lowercase {})),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

// === reject: ignores spaces in the names
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match name.trim() {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

// === reject: names that only start in the right way
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            name if name.starts_with("trim") => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

// === reject: lowercase always comes first
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.insert(0, Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}
