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
        if article.len() > longest.len() {
            longest = tidy(article);
        }
    }
    first_line(&longest).to_string()
}
