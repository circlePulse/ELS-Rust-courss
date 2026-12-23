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
