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

// === accept: longest_headline: keeps a String
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for article in articles { let clean = tidy(article); let line = first_line(&clean); if line.len() > longest.len() { longest = line.to_string(); } } longest }

// === accept: longest_headline: keeps a view into the article, tidies last
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = ""; for article in articles { let line = first_line(article); if line.len() > longest.len() { longest = line; } } tidy(longest) }

// === accept: longest_headline: a list of tidy articles
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut clean = Vec::new(); for a in articles { clean.push(tidy(a)); } let mut longest = ""; for c in &clean { let line = first_line(c); if line.len() > longest.len() { longest = line; } } longest.to_string() }

// === accept: longest_headline: tidies the line
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for article in articles { let line = tidy(first_line(article)); if line.len() > longest.len() { longest = line; } } longest }

// === accept: longest_headline: remembers the position
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut at = 0; let mut most = 0; for i in 0..articles.len() { let n = first_line(&articles[i]).len(); if n > most { most = n; at = i; } } if most == 0 { return String::new(); } tidy(first_line(&articles[at])) }

// === accept: longest_headline: first_line gives a String
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> String { for line in text.lines() { return line.to_string(); } String::new() }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let line = first_line(&tidy(a)); if line.len() > longest.len() { longest = line; } } longest }

// === accept: longest_headline: leaks nothing, rev max_by_key
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { articles.iter().rev().map(|a| tidy(first_line(a))).max_by_key(|l| l.len()).unwrap_or_default() }

// === accept: longest_headline: clears and fills again
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for article in articles { let clean = tidy(article); let line = first_line(&clean); if longest.len() < line.len() { longest.clear(); longest.push_str(line); } } return longest; }

// === accept: longest_headline: the text kept outside the loop
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut all = String::new(); for a in articles { all.push_str(first_line(a)); all.push('\n'); } let all = tidy(&all); let mut longest = ""; for l in all.lines() { if l.len() > longest.len() { longest = l; } } longest.to_string() }

// === accept: longest_headline: split at the new line
fn tidy(article: &str) -> String { article.replace('_', " ") }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let clean = tidy(a); for line in clean.split('\n') { if line.len() > longest.len() { longest = line.to_string(); } break; } } longest }

// === reject: longest_headline: unchanged
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = ""; for article in articles { let clean = tidy(article); let line = first_line(&clean); if line.len() > longest.len() { longest = line; } } longest.to_string() }

// === reject: longest_headline: the last of several
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for article in articles { let line = tidy(first_line(article)); if line.len() >= longest.len() { longest = line; } } longest }

// === reject: longest_headline: not tidied
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = ""; for article in articles { let line = first_line(article); if line.len() > longest.len() { longest = line; } } longest.to_string() }

// === reject: longest_headline: the longest line of all
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { for line in a.lines() { if line.len() > longest.len() { longest = tidy(line); } } } longest }

// === reject: longest_headline: the longest article
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = ""; for a in articles { if a.len() > longest.len() { longest = a; } } tidy(first_line(longest)) }

// === reject: longest_headline: counts characters
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let line = tidy(first_line(a)); if line.chars().count() > longest.chars().count() { longest = line; } } longest }

// === reject: longest_headline: trimmed
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let line = tidy(first_line(a)).trim().to_string(); if line.len() > longest.len() { longest = line; } } longest }

// === reject: longest_headline: several spaces become one
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let line = tidy(first_line(a)); let line = line.split_whitespace().collect::<Vec<_>>().join(" "); if line.len() > longest.len() { longest = line; } } longest }

// === reject: longest_headline: the first line that is not empty
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { if line.len() > 0 { return line; } } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let line = tidy(first_line(a)); if line.len() > longest.len() { longest = line; } } longest }

// === reject: longest_headline: panics without articles
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = tidy(first_line(&articles[0])); for a in articles { let line = tidy(first_line(a)); if line.len() > longest.len() { longest = line; } } longest }

// === reject: longest_headline: the first article only
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { for a in articles { return tidy(first_line(a)); } String::new() }

// === reject: longest_headline: only the first _
fn tidy(article: &str) -> String { article.replacen("_", " ", 1) }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let line = tidy(first_line(a)); if line.len() > longest.len() { longest = line; } } longest }

// === reject: longest_headline: _ taken away
fn tidy(article: &str) -> String { article.replace("_", "") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let line = tidy(first_line(a)); if line.len() > longest.len() { longest = line; } } longest }

// === reject: longest_headline: the shortest
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut l = String::new(); for (i, a) in articles.iter().enumerate() { let line = tidy(first_line(a)); if i == 0 || line.len() < l.len() { l = line; } } l }

// === reject: longest_headline: at most 999 articles
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles.iter().take(999) { let line = tidy(first_line(a)); if line.len() > longest.len() { longest = line; } } longest }

// === reject: longest_headline: length in a u8
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let line = tidy(first_line(a)); if line.len() as u8 > longest.len() as u8 { longest = line; } } longest }

// === reject: longest_headline: the last article
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { longest = tidy(first_line(a)); } longest }

// === reject: longest_headline: cuts at a full stop
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let line = tidy(first_line(a)); for p in line.split('.') { if p.len() > longest.len() { longest = p.to_string(); } break; } } longest }

// === accept: longest_headline: length kept beside it
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); let mut most = 0; for a in articles { let clean = tidy(a); let l = first_line(&clean); if l.len() > most { most = l.len(); longest = String::from(l); } } longest }

// === accept: longest_headline: an index loop
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = ""; for i in 0..articles.len() { let line = first_line(&articles[i]); if longest.len() < line.len() { longest = line; } } longest.replace('_', " ") }

// === accept: longest_headline: format!
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let c = tidy(a); let l = first_line(&c); if l.len() > longest.len() { longest = format!("{l}"); } } longest }

// === reject: longest_headline: compares without the spaces around it
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let l = tidy(first_line(a)); if l.trim().len() > longest.trim().len() { longest = l; } } longest }

// === reject: longest_headline: longer than the last one
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); let mut last = 0; for a in articles { let l = tidy(first_line(a)); if l.len() > last { longest = l.clone(); } last = l.len(); } longest }

// === reject: longest_headline: the whole article comes back
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); let mut most = 0; for a in articles { let l = first_line(a).len(); if l > most { most = l; longest = tidy(a); } } longest }

// === reject: longest_headline: the headline cut at the length of the first
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let l = tidy(first_line(a)); if longest.is_empty() { longest = l; } else if l.len() > longest.len() { longest = l; break; } } longest }

// === reject: longest_headline: cuts at a comma
fn tidy(article: &str) -> String { article.replace("_", " ") }
fn first_line(text: &str) -> &str { for line in text.lines() { return line; } "" }
pub fn longest_headline(articles: &Vec<String>) -> String { let mut longest = String::new(); for a in articles { let l = tidy(first_line(a)); let l = l.split(',').next().unwrap(); if l.len() > longest.len() { longest = l.to_string(); } } longest }

// === accept: keep them all, whole answer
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
    let mut clean: Vec<String> = Vec::new();
    for article in articles {
        clean.push(tidy(article));
    }
    let mut longest = "";
    for article in &clean {
        let line = first_line(article);
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest.to_string()
}
