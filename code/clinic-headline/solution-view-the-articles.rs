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
        let line = first_line(article);
        if line.len() > longest.len() {
            longest = line;
        }
    }
    tidy(longest)
}
