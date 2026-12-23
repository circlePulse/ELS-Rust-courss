// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: String::from instead of to_string
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::from("");
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() > longest.len() {
            longest = String::from(line);
        }
    }
    longest
}

// === accept: empties and fills one text
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() > longest.len() {
            longest.clear();
            longest.push_str(line);
        }
    }
    longest
}

// === accept: tidies only the first line
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let line = tidy(first_line(article));
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest
}

// === accept: keeps the whole tidy article
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let clean = tidy(article);
        if first_line(&clean).len() > first_line(&longest).len() {
            longest = clean;
        }
    }
    first_line(&longest).to_string()
}

// === accept: remembers the position
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    if articles.len() == 0 {
        return String::new();
    }
    let mut place = 0;
    for i in 0..articles.len() {
        if first_line(&articles[i]).len() > first_line(&articles[place]).len() {
            place = i;
        }
    }
    tidy(first_line(&articles[place]))
}

// === accept: replaces at the end, without tidy
fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = "";
    for article in articles {
        let line = first_line(article);
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest.replace("_", " ")
}

// === accept: keeps the length in a number of its own
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    let mut length = 0;
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() > length {
            length = line.len();
            longest = format!("{line}");
        }
    }
    longest
}

// === accept: a list of headlines
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut lines: Vec<String> = Vec::new();
    for article in articles {
        lines.push(tidy(first_line(article)));
    }
    let mut longest = "";
    for line in &lines {
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest.to_string()
}

// === accept: splits at the new line by hand
fn first_line(text: &str) -> String {
    let mut line = String::new();
    for c in text.chars() {
        if c == '\n' {
            return line;
        }
        if c == '_' {
            line.push(' ');
        } else {
            line.push(c);
        }
    }
    line
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let line = first_line(article);
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest
}

// === accept: tidies a clone of the list
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut clean = articles.clone();
    for article in &mut clean {
        *article = tidy(article);
    }
    let mut longest = "";
    for article in &clean {
        let line = first_line(article);
        if line.len() > longest.len() {
            longest = line;
        }
    }
    String::from(longest)
}

// === accept: uses a chain
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = "";
    for line in articles.iter().map(|article| first_line(article)) {
        if line.len() > longest.len() {
            longest = line;
        }
    }
    tidy(longest)
}

// === reject: changes nothing
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = "";
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest.to_string()
}

// === reject: a String that is given a view
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest
}

// === reject: a String that lives in the loop only
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = "";
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean).to_string();
        if line.len() > longest.len() {
            longest = &line;
        }
    }
    longest.to_string()
}

// === reject: frees the text by hand
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = "";
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() > longest.len() {
            longest = line;
        }
        drop(clean);
    }
    longest.to_string()
}

// === reject: the last headline
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        longest = tidy(first_line(article));
    }
    longest
}

// === reject: the shortest headline
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let line = tidy(first_line(article));
        if longest.len() == 0 || line.len() < longest.len() {
            longest = line;
        }
    }
    longest
}

// === reject: the whole article
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let clean = tidy(article);
        if first_line(&clean).len() > first_line(&longest).len() {
            longest = clean;
        }
    }
    longest
}

// === reject: needs an article
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = tidy(first_line(&articles[0]));
    for article in articles {
        let line = tidy(first_line(article));
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest
}

// === reject: counts letters
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let line = tidy(first_line(article));
        if line.chars().count() > longest.chars().count() {
            longest = line;
        }
    }
    longest
}

// === reject: trims the headline
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean).trim();
        if line.len() > longest.len() {
            longest = line.to_string();
        }
    }
    longest
}

// === reject: takes the _ away
fn tidy(article: &str) -> String {
    article.replace("_", "")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() > longest.len() {
            longest = line.to_string();
        }
    }
    longest
}

// === reject: the longest line of all
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        for line in article.lines() {
            if line.len() > longest.len() {
                longest = tidy(line);
            }
        }
    }
    longest
}

// === reject: forgets the first article
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for i in 1..articles.len() {
        let line = tidy(first_line(&articles[i]));
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest
}

// === reject: joins all headlines
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        return line;
    }
    ""
}

pub fn longest_headline(articles: &Vec<String>) -> String {
    let mut longest = String::new();
    for article in articles {
        let line = tidy(first_line(article));
        if line.len() > longest.len() {
            longest.push_str(&line);
        }
    }
    longest
}
