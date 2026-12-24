fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        if line != "" {
            return line;
        }
    }
    ""
}

pub fn longest_headline(articles: &[String]) -> String {
    let mut longest = String::new();
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() >= longest.len() {
            longest = line.to_string();
        }
    }
    longest
}
