use exercise::{longest, report};

fn list(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

// one word of each length from 0 to `most` bytes, in a mixed order
fn mixed(most: usize) -> Vec<String> {
    (0..=most).map(|i| "x".repeat(i * 37 % (most + 1))).collect()
}

#[test]
fn longest_finds_the_longest_text() {
    let found: String = longest(&list(&["at", "boat", "sea"]));
    assert_eq!(found, "boat", "longest([\"at\", \"boat\", \"sea\"])");
    assert_eq!(longest(&list(&["ropes", "at", "sea"])), "ropes", "longest([\"ropes\", \"at\", \"sea\"])");
    assert_eq!(longest(&list(&["at", "sea", "ropes"])), "ropes", "longest([\"at\", \"sea\", \"ropes\"])");
    assert_eq!(longest(&list(&["boat"])), "boat", "longest([\"boat\"])");
}

#[test]
fn longest_gives_the_first_of_several() {
    assert_eq!(longest(&list(&["at", "tide", "boat", "sea"])), "tide", "longest([\"at\", \"tide\", \"boat\", \"sea\"])");
    assert_eq!(longest(&list(&["tide", "boat", "sail"])), "tide", "longest([\"tide\", \"boat\", \"sail\"])");
}

#[test]
fn longest_counts_bytes_and_every_sign() {
    assert_eq!(longest(&list(&["net", "né!", "sea"])), "né!", "longest([\"net\", \"né!\", \"sea\"]), because é takes two bytes");
    assert_eq!(longest(&list(&["sea", " at ", "a\0b"])), " at ", "longest([\"sea\", \" at \", \"a\\0b\"])");
    assert_eq!(longest(&list(&["", "", ""])), "", "longest([\"\", \"\", \"\"])");
    let mut roomy = String::with_capacity(500); // a text may have room to grow
    roomy.push_str("at");
    assert_eq!(longest(&vec![roomy, String::from("sea")]), "sea", "longest([\"at\", \"sea\"]), where \"at\" has room to grow");
}

#[test]
fn longest_works_for_every_position() {
    for size in (1..=130).chain([255, 256, 257, 500, 1000]) {
        for position in [0, size * 7 / 10, size - 1] {
            let mut words = vec![String::from("net"); size];
            words[position] = String::from("harbour");
            assert_eq!(longest(&words), "harbour", "longest of {size} strings, where \"harbour\" is at index {position}");
        }
    }
    let words = mixed(1000)[..1000].to_vec();
    assert_eq!(longest(&words).len(), words.iter().map(|word| word.len()).max().unwrap(), "the length of the longest of 1000 strings with up to 1000 bytes");
}

#[test]
fn the_caller_keeps_the_list() {
    let words = list(&["at", "boat", "sea"]);
    for round in ["first", "second"] {
        assert_eq!(longest(&words), "boat", "longest([\"at\", \"boat\", \"sea\"]), {round} time");
    }
    assert_eq!(words, ["at", "boat", "sea"], "the list after longest was called");
}

#[test]
fn report_names_all_texts_and_the_longest() {
    let text: String = report(list(&["boat", "at", "sea"]));
    assert_eq!(text, "boat at sea (longest: boat)", "report([\"boat\", \"at\", \"sea\"])");
    assert_eq!(report(list(&["at", "sea", "ropes"])), "at sea ropes (longest: ropes)", "report([\"at\", \"sea\", \"ropes\"])");
    assert_eq!(report(list(&["at", "tide", "boat"])), "at tide boat (longest: tide)", "report([\"at\", \"tide\", \"boat\"])");
}

#[test]
fn report_works_for_a_single_text() {
    assert_eq!(report(list(&["boat"])), "boat (longest: boat)", "report([\"boat\"])");
    assert_eq!(report(list(&[""])), " (longest: )", "report([\"\"])");
}

#[test]
fn report_leaves_the_texts_as_they_are() {
    assert_eq!(report(list(&[" at ", "", "{name}", "C:\\new", "né"])), " at   {name} C:\\new né (longest: {name})", "report([\" at \", \"\", \"{{name}}\", \"C:\\\\new\", \"né\"])");
}

#[test]
fn report_works_for_every_size() {
    let mut words = Vec::new();
    let mut expected = String::new();
    for size in 1..=1000 {
        words.push(if size == 3 { String::from("harbour") } else { String::from("net") });
        expected.push_str(&words[size - 1]);
        expected.push_str(" ");
        if size <= 130 || size == 1000 {
            let found = if size < 3 { "net" } else { "harbour" };
            assert_eq!(report(words.clone()), format!("{expected}(longest: {found})"), "report of {size} strings");
        }
    }
}
