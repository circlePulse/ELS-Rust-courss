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
