// === accept: writes the second line first, then gives the name away
pub fn receipt(customer: String) -> String {
    let below = format!("\nPaid by {customer}");
    banner(customer) + &below
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: a template filled in with a single replace
pub fn receipt(customer: String) -> String {
    // replace goes over the template once and never looks at what it put in,
    // so a customer who is called NAME is no problem
    "*** NAME ***\nPaid by NAME".replace("NAME", &customer)
}

// === accept: cuts the name out of the finished banner by position
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = &top[4..top.len() - 4];
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: takes the stars off again with strip_prefix and strip_suffix
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let customer = top
        .strip_prefix("*** ")
        .and_then(|rest| rest.strip_suffix(" ***"))
        .expect("banner always puts the stars there");
    [top.as_str(), "\n", "Paid by ", customer].concat()
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: a struct that owns the name and knows how to show itself
use std::fmt;

struct Receipt {
    customer: String,
}

impl Receipt {
    fn banner(&self) -> String {
        format!("*** {} ***", self.customer)
    }
}

impl fmt::Display for Receipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.banner())?;
        write!(f, "Paid by {}", self.customer)
    }
}

pub fn receipt(customer: String) -> String {
    Receipt { customer }.to_string()
}

// === accept: two owners of one name with Rc
use std::rc::Rc;

pub fn receipt(customer: String) -> String {
    let customer = Rc::new(customer);
    let top = banner(Rc::clone(&customer));
    format!("{top}\nPaid by {customer}")
}

fn banner(name: Rc<String>) -> String {
    format!("*** {name} ***")
}

// === accept: changes the name itself into the receipt, in place
pub fn receipt(mut customer: String) -> String {
    let length = customer.len();
    customer.insert_str(0, "*** ");
    customer.push_str(" ***\nPaid by ");
    let again = customer[4..4 + length].to_string();
    customer.push_str(&again);
    customer
}

// === accept: banner changes a text that it borrows with &mut
pub fn receipt(customer: String) -> String {
    let mut top = customer.clone();
    banner(&mut top);
    top.push('\n');
    top.push_str("Paid by ");
    top.push_str(&customer);
    top
}

fn banner(text: &mut String) {
    text.insert_str(0, "*** ");
    *text += " ***";
}

// === accept: only iterators over letters, collected at the end
pub fn receipt(customer: String) -> String {
    let name = || customer.chars();
    "*** "
        .chars()
        .chain(name())
        .chain(" ***".chars())
        .chain(std::iter::once('\n'))
        .chain("Paid by ".chars())
        .chain(name())
        .collect()
}

// === accept: a real line break inside the quotes, and very odd formatting
pub fn receipt ( customer
    : String )
-> String { let top
    =   banner ( customer . clone ( ) ) ; return format ! ( "{}
Paid by {}" , top , customer ) ; }

fn banner(name:String)->String{format!("*** {name} ***")}

// === accept: a backslash at the end of the line swallows the indentation
pub fn receipt(customer: String) -> String {
    format!(
        "{}\n\
         Paid by {customer}",
        banner(&customer)
    )
}

fn banner(name: &String) -> String {
    String::from("*** ") + name + " ***"
}

// === accept: writes into one String with writeln! and write!
use std::fmt::Write;

pub fn receipt(customer: String) -> String {
    let mut out = String::new();
    writeln!(out, "{}", banner(&customer)).unwrap();
    write!(out, "Paid by {customer}").unwrap();
    out
}

fn banner(name: impl std::fmt::Display) -> String {
    format!("*** {name} ***")
}

// === accept: another thread makes the banner and sends the name back
use std::sync::mpsc;
use std::thread;

pub fn receipt(customer: String) -> String {
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        let top = banner(&customer);
        sender.send(customer).unwrap();
        top
    });
    let customer = receiver.recv().unwrap();
    let top = worker.join().unwrap();
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === accept: a list of two names, and each line takes one out
pub fn receipt(customer: String) -> String {
    let mut names = vec![customer; 2];
    let lines = [
        banner(names.pop().unwrap()),
        format!("Paid by {}", names.pop().unwrap()),
    ];
    lines.join("\n")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === accept: works on bytes and builds the text at the end
pub fn receipt(customer: String) -> String {
    let name = customer.into_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(2 * name.len() + 17);
    for part in [&b"*** "[..], &name, b" ***", b"\x0a", b"Paid by ", &name] {
        out.extend_from_slice(part);
    }
    String::from_utf8(out).unwrap()
}

// === accept: a macro makes the banner, so nothing is given away
macro_rules! banner {
    ($name:expr) => {
        concat!("*** ", "{}", " ***").replacen("{}", &$name, 1)
    };
}

pub fn receipt(customer: String) -> String {
    let top = banner!(customer);
    println!("printing a receipt");
    format!("{top}\nPaid by {customer}")
}

// === accept: a scratch text that lives between calls but is cleared each time
use std::cell::RefCell;

thread_local! {
    static PAPER: RefCell<String> = RefCell::new(String::from("not used yet"));
}

pub fn receipt(customer: String) -> String {
    PAPER.with(|paper| {
        let mut paper = paper.borrow_mut();
        paper.clear();
        paper.push_str(&banner(&customer));
        paper.push('\n');
        paper.push_str("Paid by ");
        paper.push_str(&customer);
        paper.clone()
    })
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === accept: lends the name out through an Option and puts it back
pub fn receipt(customer: String) -> String {
    let mut pocket = Some(customer);
    let top = banner(&mut pocket);
    match pocket {
        Some(name) => format!("{top}\nPaid by {name}"),
        None => unreachable!("banner puts the name back"),
    }
}

fn banner(pocket: &mut Option<String>) -> String {
    let name = pocket.take().unwrap();
    let text = format!("*** {name} ***");
    *pocket = Some(name);
    text
}

// === accept: everything lives in a private module, and only receipt is shown outside
mod till {
    pub(super) struct Name(String);

    impl From<String> for Name {
        fn from(text: String) -> Self {
            Name(text)
        }
    }

    impl Name {
        fn banner(&self) -> String {
            format!("*** {} ***", self.0)
        }
    }

    pub fn receipt(customer: String) -> String {
        let name = Name::from(customer);
        let mut text = name.banner();
        text.extend(["\n", "Paid by ", &name.0]);
        text
    }
}

pub use till::receipt;

// === reject: makes the copy one line too late
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let copy = customer.clone();
    format!("{top}\nPaid by {copy}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: banner gives back two things, but only one name is there for them
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> (String, String) {
    let text = format!("*** {name} ***");
    (text, name)
}

// === reject: returns a &'static str instead of a String
pub fn receipt(customer: String) -> &'static str {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}").leak()
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: Windows line ending between the lines (again)
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\r\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: gets the name back with split, and loses names that contain three stars
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let middle = top.split("***").nth(1).unwrap();
    let name = &middle[1..middle.len().max(2) - 1];
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: gets the name back with trim_start_matches, which takes off more than one
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top
        .trim_start_matches("*** ")
        .strip_suffix(" ***")
        .unwrap_or("");
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: gets the name back as the second word of the banner
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    let name = top.split(' ').nth(1).unwrap_or_default().to_string();
    format!("{top}\nPaid by {name}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: fills the template in two steps, so a name like `Mr {payer}` is filled in as well
pub fn receipt(customer: String) -> String {
    "*** {customer} ***\nPaid by {payer}"
        .replace("{customer}", &customer)
        .replace("{payer}", &customer)
}

// === reject: turns a backslash and an n in the name into a new line
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    let text = format!(r"{top}\nPaid by {customer}");
    text.replace(r"\n", "\n")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}

// === reject: the banner is only made once and then remembered
use std::sync::OnceLock;

static BANNER: OnceLock<String> = OnceLock::new();

pub fn receipt(customer: String) -> String {
    let top = BANNER.get_or_init(|| banner(customer.clone()));
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: keeps the names in a static list and always reads the first one
use std::sync::Mutex;

static CUSTOMERS: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn receipt(customer: String) -> String {
    CUSTOMERS.lock().unwrap().push(customer.clone());
    let top = banner(customer);
    let customers = CUSTOMERS.lock().unwrap();
    format!("{top}\nPaid by {}", customers[0])
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: an empty name gets no receipt
pub fn receipt(customer: String) -> String {
    if customer.is_empty() {
        return String::new();
    }
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: a width of 1 turns an empty name into a space
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name:^1} ***")
}

// === reject: the second line stops after 100 letters
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer:.100}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: counts the bytes of the name in a u8
pub fn receipt(customer: String) -> String {
    let length = customer.len() as u8;
    let mut text = banner(customer);
    text.push_str("\nPaid by ");
    let mut name = Vec::new();
    for i in 0..length {
        name.push(text.as_bytes()[4 + i as usize]);
    }
    text + &String::from_utf8_lossy(&name)
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: copies the name word by word and loses double spaces, tabs and line breaks
pub fn receipt(customer: String) -> String {
    let copy = customer.split_whitespace().collect::<Vec<_>>().join(" ");
    let top = banner(customer);
    format!("{top}\nPaid by {copy}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: takes the first line of the receipt with lines(), which cuts a name with a line break
pub fn receipt(customer: String) -> String {
    let all = format!("{}\nPaid by {customer}", banner(customer.clone()));
    let lines: Vec<&str> = all.lines().take(2).collect();
    lines.join("\n")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: shows the name with {:?}, so with quotes around it
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer:?}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}

// === reject: Ada always pays
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by Ada")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
