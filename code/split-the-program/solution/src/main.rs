use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
