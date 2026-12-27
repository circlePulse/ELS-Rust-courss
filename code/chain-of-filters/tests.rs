use exercise::{build, run, Filter, Lowercase, Replace, Trim};

// A filter that only the test knows.
struct Repeat {
    times: usize,
}

impl Filter for Repeat {
    fn apply(&self, text: &str) -> String {
        text.repeat(self.times)
    }
}

fn replace(from: &str, to: &str) -> Replace {
    Replace { from: from.to_string(), to: to.to_string() }
}

fn cleaned(names: &[&str], text: &str) -> Result<String, String> {
    match build(names) {
        Ok(filters) => Ok(run(&filters, text)),
        Err(message) => Err(message),
    }
}

#[test]
fn apply_of_each_filter() {
    for (text, expected) in [("  a b ", "a b"), ("", ""), ("   ", ""), ("ab", "ab"), (" é ", "é")] {
        assert_eq!(Trim {}.apply(text), expected, "Trim with {text:?}");
    }
    for (text, expected) in [("Ada LOVES Tea", "ada loves tea"), ("", ""), ("ÉTÉ 7", "été 7"), (" X ", " x ")] {
        assert_eq!(Lowercase {}.apply(text), expected, "Lowercase with {text:?}");
    }
    for (from, to, text, expected) in [("tea", "coffee", "tea and tea", "coffee and coffee"), ("-", "", "a-b--c", "abc"), ("x", "y", "abc", "abc"), ("aa", "a", "aaaa", "aa"), ("e", "é", "tee", "téé")] {
        assert_eq!(replace(from, to).apply(text), expected, "Replace from {from:?} to {to:?} with {text:?}");
        let same = replace(from, to);
        assert_eq!(same.apply(text), same.apply(text), "the same Replace twice with {text:?}");
    }
}

#[test]
fn run_applies_the_filters_in_order() {
    assert_eq!(run(&[], " As It Is, "), " As It Is, ", "run without any filters");
    let one: Vec<Box<dyn Filter>> = vec![Box::new(replace("a", "b")), Box::new(replace("b", "c"))];
    assert_eq!(run(&one, "aba"), "ccc", "run with a to b, then b to c");
    let two: Vec<Box<dyn Filter>> = vec![Box::new(replace("b", "c")), Box::new(replace("a", "b"))];
    assert_eq!(run(&two, "aba"), "bcb", "run with b to c, then a to b");
    let three: Vec<Box<dyn Filter>> = vec![Box::new(replace("-", " ")), Box::new(Trim {}), Box::new(Lowercase {})];
    assert_eq!(run(&three, "-Red-Rope-"), "red rope", "run with - to a space, Trim and Lowercase");
    assert_eq!(run(&three, "-Red-Rope-"), "red rope", "the same filters a second time");
}

#[test]
fn run_works_with_filters_from_elsewhere() {
    let filters: Vec<Box<dyn Filter>> = vec![Box::new(Repeat { times: 2 }), Box::new(Trim {}), Box::new(Repeat { times: 3 })];
    assert_eq!(run(&filters, " ab "), "ab  abab  abab  ab", "run with a filter of the test: twice, Trim, three times");
}

#[test]
fn build_knows_three_names() {
    for (names, text, expected) in [
        (&["trim"][..], "  Red, Rope ", "Red, Rope"),
        (&["lowercase"], " Red, Rope ", " red, rope "),
        (&["no-commas"], " Red, Rope, ", " Red Rope "),
        (&["trim", "lowercase", "no-commas"], " Red, Rope, ", "red rope"),
        (&["trim", "no-commas"], ", a ,", " a "),
        (&["no-commas", "trim"], ", a ,", "a"),
        (&["no-commas", "no-commas", "lowercase"], "A,B,,C", "abc"),
        (&[], " As It Is, ", " As It Is, "),
    ] {
        assert_eq!(cleaned(names, text), Ok(expected.to_string()), "build({names:?}), then run with {text:?}");
    }
    assert_eq!(build(&["trim", "trim", "lowercase"]).map(|filters| filters.len()), Ok(3), "the number of filters from build([\"trim\", \"trim\", \"lowercase\"])");
    let Ok(filters) = build(&["trim", "lowercase", "no-commas"]) else { panic!("build([\"trim\", \"lowercase\", \"no-commas\"]) should return the filters") };
    for (i, expected) in ["A,B", " a,b ", " AB "].into_iter().enumerate() {
        assert_eq!(filters[i].apply(" A,B "), expected, "filter {i} alone, from build([\"trim\", \"lowercase\", \"no-commas\"])");
    }
}

#[test]
fn build_returns_an_error_for_an_unknown_name() {
    for (names, unknown) in [(&["shout"][..], "shout"), (&["trim", "Trim"], "Trim"), (&["", "trim"], ""), (&["trim", "lower", "upper"], "lower"), (&["lowercase", "no-commas", "no commas"], "no commas"), (&["trim "], "trim "), (&["trimmed"], "trimmed")] {
        assert_eq!(cleaned(names, "a"), Err(format!("unknown filter: {unknown}")), "build({names:?})");
    }
}
