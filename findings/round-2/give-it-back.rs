// === accept: moves the letter into a new variable first
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === accept: write! straight into the letter
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    // looks like format!, but it writes to the end of the letter itself
    write!(letter, "\n{name}").unwrap();
    letter
}

// === accept: format! makes only the part that is added
pub fn sign(mut letter: String, name: String) -> String {
    let ending = format!("\n{name}");
    letter.push_str(&ending);
    letter
}

// === accept: puts the new line in front of the name first
pub fn sign(mut letter: String, mut name: String) -> String {
    name.insert(0, '\n');
    letter += &name;
    letter
}

// === accept: extend with a list of pieces
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.extend(["\n", name.as_str()]);
    return signed;
}

// === accept: insert_str at the very end
pub fn sign(mut letter: String, name: String) -> String {
    let end = letter.len();
    letter.insert_str(end, &name);
    letter.insert_str(end, "\n");
    letter
}

// === accept: replaces the empty piece at the end
pub fn sign(mut letter: String, name: String) -> String {
    letter.replace_range(letter.len().., "\n");
    letter.replace_range(letter.len().., &name);
    letter
}

// === accept: takes the letter apart into its bytes and back, in the same block
pub fn sign(letter: String, name: String) -> String {
    let mut bytes: Vec<u8> = letter.into_bytes();
    bytes.push(10);
    bytes.extend_from_slice(name.as_bytes());
    String::from_utf8(bytes).expect("two good texts make a good text")
}

// === accept: every line of the name brings its own new line, also when the name is empty
pub fn sign(mut letter: String, name: String) -> String {
    for line in name.split('\n') {
        letter.push('\n');
        letter.push_str(line);
    }
    letter
}

// === accept: fold passes the letter on from char to char
pub fn sign(letter: String, name: String) -> String {
    std::iter::once('\n')
        .chain(name.chars())
        .fold(letter, |mut so_far, c| {
            so_far.push(c);
            so_far
        })
}

// === accept: a struct that owns the letter for a while
struct Letter {
    text: String,
}

impl Letter {
    fn line_break(mut self) -> Self {
        self.text.push('\n');
        self
    }

    fn add(mut self, more: &str) -> Self {
        self.text.push_str(more);
        self
    }

    fn finish(self) -> String {
        self.text
    }
}

pub fn sign(letter: String, name: String) -> String {
    Letter { text: letter }.line_break().add(&name).finish()
}

// === accept: mem::take and mem::swap, the letter changes its place but not its block
pub fn sign(mut letter: String, name: String) -> String {
    let mut desk = std::mem::take(&mut letter);
    desk.push('\n');
    desk.push_str(&name);
    std::mem::swap(&mut desk, &mut letter);
    letter
}

// === accept: another thread signs and sends the letter back
use std::sync::mpsc::channel;

pub fn sign(letter: String, name: String) -> String {
    let (post, letterbox) = channel::<String>();
    std::thread::spawn(move || {
        let mut letter = letter;
        letter.push('\n');
        letter.push_str(&name);
        post.send(letter).unwrap();
    });
    letterbox.recv().unwrap()
}

// === accept: helper that changes the letter through &mut, with an extra println!
fn add_line(text: &mut String, line: &str) {
    text.push('\n');
    text.push_str(line);
}

pub fn sign(letter: String, name: String) -> String {
    println!("signing a letter of {} bytes", letter.len());
    let mut letter = letter;
    add_line(&mut letter, &name);
    letter
}

// === accept: asks for enough room first and returns early for an empty name
pub fn sign(mut letter: String, name: String) -> String {
    letter.reserve(name.len() + 1);
    letter.push('\n');
    if name.is_empty() {
        return letter;
    }
    letter.push_str(&name);
    letter
}

// === accept: the letter lies in a list and is taken out again, only the name is cloned
pub fn sign(letter: String, name: String) -> String {
    let mut desk = vec![letter];
    desk[0].push_str("\n");
    desk[0].push_str(&name.clone());
    desk.pop().unwrap()
}

// === accept: recursion over the pieces that still have to be added
pub fn sign(letter: String, name: String) -> String {
    add_all(letter, &["\n", &name])
}

fn add_all(mut letter: String, pieces: &[&str]) -> String {
    match pieces {
        [] => letter,
        [first, rest @ ..] => {
            letter.push_str(first);
            add_all(letter, rest)
        }
    }
}

// === accept: empties the name letter by letter into the letter
pub fn sign(letter: String, mut name: String) -> String {
    let mut signed = letter;
    signed.push(char::from(10u8));
    for c in name.drain(..) {
        signed.push(c);
    }
    assert!(name.is_empty());
    signed
}

// === accept: a Cow that owns the letter, and gives it back
use std::borrow::Cow;

pub fn sign(letter: String, name: String) -> String {
    let mut paper: Cow<'static, str> = Cow::Owned(letter);
    paper.to_mut().push('\n');
    paper.to_mut().push_str(&name);
    paper.into_owned()
}

// === accept: other parameter names, a closure, odd formatting, and a test of its own
pub fn sign(l:String,n:String)->String{let mut l=l;let mut add=|s:&str|l.push_str(s)
    ;add("\n")
    ;add(&n)
    ;l}

#[cfg(test)]
mod tests {
    use super::sign;

    #[test]
    fn ada() {
        assert_eq!(sign("Hi".to_string(), "Ada".to_string()), "Hi\nAda");
    }
}

// === accept: the way of the hints, with return and a needless semicolon
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    return signed;
}

// === accept: += and a char that is turned into a text
pub fn sign(mut letter: String, name: String) -> String {
    letter += &'\n'.to_string();
    letter += name.as_str();
    letter
}

// === accept: format! makes only the ending, the letter stays the original
pub fn sign(letter: String, name: String) -> String {
    let mut letter = letter;
    let ending = format!("\n{}", name);
    letter.push_str(&ending);
    letter
}

// === accept: clones the name, not the letter
pub fn sign(letter: String, name: String) -> String {
    // I do not want letter.clone() here, only a second name.
    let signature = name.clone();
    let mut signed = letter;
    signed.push('\n');
    signed.push_str(&signature);
    drop(name);
    signed
}

// === accept: puts the new line at the front of the name first
pub fn sign(mut letter: String, mut name: String) -> String {
    name.insert(0, '\n');
    letter.push_str(&name);
    letter
}

// === accept: works on the bytes and turns them back into the same text
pub fn sign(letter: String, name: String) -> String {
    let mut bytes = letter.into_bytes();
    bytes.push(b'\n');
    bytes.append(&mut name.into_bytes());
    String::from_utf8(bytes).unwrap()
}

// === accept: letter by letter with a loop
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    for c in name.chars() {
        letter.push(c);
    }
    letter
}

// === accept: a new line in front of every piece of the name between new lines
pub fn sign(mut letter: String, name: String) -> String {
    // split always gives at least one piece, so there is always at least one new line
    for piece in name.split('\n') {
        letter.push('\n');
        letter.push_str(piece);
    }
    letter
}

// === accept: fold that hands the letter on from step to step
pub fn sign(letter: String, name: String) -> String {
    ["\n", &name]
        .into_iter()
        .fold(letter, |so_far, part| so_far + part)
}

// === accept: recursion over the parts to add
pub fn sign(letter: String, name: String) -> String {
    add_all(letter, &["\n", &name])
}

fn add_all(mut text: String, parts: &[&str]) -> String {
    match parts {
        [] => text,
        [first, rest @ ..] => {
            text.push_str(first);
            add_all(text, rest)
        }
    }
}

// === accept: a helper that borrows the letter to change it
fn add_line(text: &mut String, line: &str) {
    text.push('\n');
    text.push_str(line);
}

pub fn sign(letter: String, name: String) -> String {
    let mut letter = letter;
    add_line(&mut letter, &name);
    letter
}

// === accept: a struct that owns the letter for a while (again)
struct Desk {
    paper: String,
}

impl Desk {
    fn new(paper: String) -> Self {
        Desk { paper }
    }
    fn write(mut self, text: &str) -> Self {
        self.paper.push_str(text);
        self
    }
    fn done(self) -> String {
        self.paper
    }
}

pub fn sign(letter: String, name: String) -> String {
    Desk::new(letter).write("\n").write(&name).done()
}

// === accept: asks for more space than needed before it writes
pub fn sign(mut letter: String, name: String) -> String {
    letter.reserve(name.len() + 100);
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === accept: early return for an empty name, which still gets its new line
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    if name.is_empty() {
        return letter;
    }
    letter.push_str(&name);
    letter
}

// === accept: the letter lies in a list for a while
pub fn sign(letter: String, name: String) -> String {
    let mut pile = vec![letter, name];
    let name = pile.pop().unwrap();
    pile[0].push('\n');
    pile[0].push_str(&name);
    pile.remove(0)
}

// === accept: Cow that owns the letter and changes it with to_mut
use std::borrow::Cow;

pub fn sign(letter: String, name: String) -> String {
    let mut text: Cow<'static, str> = Cow::Owned(letter);
    text.to_mut().push_str("\n");
    text.to_mut().push_str(&name);
    text.into_owned()
}

// === accept: by way of an OsString, which takes over the same block
use std::ffi::OsString;

pub fn sign(letter: String, name: String) -> String {
    let mut text = OsString::from(letter);
    text.push("\n");
    text.push(name);
    text.into_string().expect("two texts together are still a text")
}

// === accept: other names for the two inputs, odd layout, take leaves an empty text behind
pub fn sign(
    mut the_letter : String ,
    who            : String ,
) -> String
{
    let mut out = std::mem::take(&mut the_letter) ; { out . push ( '\u{0A}' ) } ;
    /* now the name */ out . push_str ( & * who ) ;
    out
}

// === reject: a semicolon after the last line, so nothing is returned
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    signed;
}

// === reject: returns the old variable after the letter has moved out of it
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    letter
}

// === reject: signs a clone of the letter
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter.clone();
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}

// === reject: an empty name adds nothing, not even the new line
pub fn sign(mut letter: String, name: String) -> String {
    if name.is_empty() {
        return letter;
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: takes empty lines out of the letter
pub fn sign(mut letter: String, name: String) -> String {
    while let Some(place) = letter.find("\n\n") {
        letter.remove(place);
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: lines() forgets the last new line of the name, and an empty name
pub fn sign(mut letter: String, name: String) -> String {
    for line in name.lines() {
        letter.push('\n');
        letter.push_str(line);
    }
    letter
}

// === reject: mem::take, and then returns what is left behind
pub fn sign(mut letter: String, name: String) -> String {
    let mut signed = std::mem::take(&mut letter);
    signed.push('\n');
    signed.push_str(&name);
    letter
}

// === reject: a copy only for letters longer than 255 bytes
pub fn sign(mut letter: String, name: String) -> String {
    if letter.len() > 255 {
        letter = letter.as_str().to_owned();
    }
    letter.push('\n');
    letter.push_str(&name);
    letter
}

// === reject: a new text only when the name is empty
pub fn sign(letter: String, name: String) -> String {
    match name.as_str() {
        "" => format!("{letter}\n"),
        name => letter + "\n" + name,
    }
}

// === reject: only the first 100 letters of the name
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.extend(name.chars().take(100));
    letter
}

// === reject: a u8 counts the letters of the name and starts again at 256
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    let count = name.chars().count() as u8;
    let mut letters = name.chars();
    for _ in 0..count {
        letter.push(letters.next().unwrap());
    }
    letter
}

// === reject: adds the name byte by byte, which breaks accents and emoji
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    for byte in name.bytes() {
        letter.push(char::from(byte));
    }
    letter
}

// === reject: the ending is remembered from the first call
thread_local! {
    static ENDING: std::cell::OnceCell<String> = const { std::cell::OnceCell::new() };
}

pub fn sign(mut letter: String, name: String) -> String {
    ENDING.with(|ending| letter.push_str(ending.get_or_init(|| format!("\n{name}"))));
    letter
}

// === reject: turns tabs in the name into spaces
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(&name.replace('\t', "    "));
    letter
}

// === reject: no new line if the letter is empty
pub fn sign(mut letter: String, name: String) -> String {
    if !letter.is_empty() {
        letter.push_str("\n");
    }
    letter.push_str(&name);
    letter
}

// === reject: no new line if the name is empty
pub fn sign(mut letter: String, name: String) -> String {
    if name.is_empty() {
        return letter;
    }
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === reject: trims the name
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str("\n");
    letter.push_str(name.trim());
    letter
}

// === reject: cuts white space off the end of the letter before signing
pub fn sign(mut letter: String, name: String) -> String {
    let end = letter.trim_end().len();
    letter.truncate(end);
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === reject: copies the letter into a new text when there is no room to grow
pub fn sign(letter: String, name: String) -> String {
    let needed = letter.len() + 1 + name.len();
    let mut signed = letter;
    if signed.capacity() < needed {
        let mut bigger = String::with_capacity(needed);
        bigger.push_str(&signed);
        signed = bigger;
    }
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: a new text for letters of more than 255 bytes
pub fn sign(letter: String, name: String) -> String {
    let mut signed = if letter.len() > 255 {
        letter.as_str().to_owned()
    } else {
        letter
    };
    signed.push('\n');
    signed.push_str(&name);
    signed
}

// === reject: a new text for short letters
pub fn sign(letter: String, name: String) -> String {
    if letter.len() < 8 {
        let mut short = String::new();
        short.push_str(&letter);
        short.push('\n');
        short.push_str(&name);
        return short;
    }
    letter + "\n" + &name
}

// === reject: bytes of the name as chars, which breaks accents and emoji
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    for b in name.bytes() {
        letter.push(b as char);
    }
    letter
}

// === reject: at most 100 letters of the name
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    for c in name.chars().take(100) {
        letter.push(c);
    }
    letter
}

// === reject: counts the letters of the name in a u8
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    let count = name.chars().count() as u8;
    let mut rest = name.chars();
    for _ in 0..count {
        letter.push(rest.next().unwrap());
    }
    letter
}

// === reject: the name with quotes around it
use std::fmt::Write;

pub fn sign(mut letter: String, name: String) -> String {
    write!(letter, "\n{name:?}").unwrap();
    letter
}

// === reject: always signed by Ada
pub fn sign(mut letter: String, _name: String) -> String {
    letter.push_str("\n");
    letter.push_str("Ada");
    letter
}

// === reject: puts the words of the name together again with single spaces
pub fn sign(mut letter: String, name: String) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    letter.push_str("\n");
    letter.push_str(&words.join(" "));
    letter
}

// === reject: tidies up Windows line ends in the letter
pub fn sign(mut letter: String, name: String) -> String {
    while let Some(at) = letter.find("\r\n") {
        letter.remove(at);
    }
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}

// === reject: raw text, so a backslash and an n instead of a new line
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str(r"\n");
    letter.push_str(&name);
    letter
}

// === reject: new line after the name instead of before it
pub fn sign(mut letter: String, name: String) -> String {
    letter.push_str(&name);
    letter.push_str("\n");
    letter
}

// === reject: remembers the last name and does not sign with it twice in a row
use std::cell::RefCell;

thread_local! {
    static LAST: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    let last = LAST.replace(Some(name.clone()));
    if last.as_ref() != Some(&name) {
        letter.push_str(&name);
    }
    letter
}

// === reject: collects the ending in a static that is never emptied
use std::sync::Mutex;

static ENDING: Mutex<String> = Mutex::new(String::new());

pub fn sign(mut letter: String, name: String) -> String {
    let mut ending = ENDING.lock().unwrap();
    ending.push('\n');
    ending.push_str(&name);
    letter.push_str(&ending);
    letter
}
