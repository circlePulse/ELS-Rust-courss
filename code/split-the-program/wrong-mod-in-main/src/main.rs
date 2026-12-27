mod report;
mod votes;

use report::table;
use votes::count_votes;

fn main() {
    let text = "tea\ncoffee\ntea\n\nwater\ntea\ncoffee\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
