use exercise::{count_longer, longest, report, same_length, total_length};

fn list(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

// one word of each length from 0 to `most` bytes, in a mixed order
fn mixed(most: usize) -> Vec<String> {
    (0..=most).map(|i| "x".repeat(i * 37 % (most + 1))).collect()
}

#[test]
fn same_length_compares_two_lengths() {
    let (boat, tide, ropes) = (String::from("boat"), String::from("tide"), String::from("ropes"));
    assert!(same_length(&boat, &tide), "same_length(\"boat\", \"tide\") should be true");
    assert!(!same_length(&boat, &ropes), "same_length(\"boat\", \"ropes\") should be false");
    assert!(!same_length(&ropes, &boat), "same_length(\"ropes\", \"boat\") should be false");
    assert!(same_length(&boat, &boat), "same_length(\"boat\", \"boat\") should be true");
    assert!(same_length(&String::new(), &String::new()), "same_length(\"\", \"\") should be true");
}

#[test]
fn same_length_works_for_every_length() {
    let texts: Vec<String> = (0..=1000).map(|n| "a".repeat(n)).collect();
    let others: Vec<String> = (0..=1000).map(|n| "b".repeat(n)).collect();
    for (n, a) in texts.iter().enumerate() {
        assert!(same_length(a, &others[n]), "same_length of two texts with {n} bytes each should be true");
        for step in [1, 2, 4, 8, 16, 32, 64, 128, 256, 512] {
            let other = n ^ step; // `step` more or `step` less than n
            if other <= 1000 {
                assert!(!same_length(a, &others[other]), "same_length of two texts with {n} and {other} bytes should be false");
            }
        }
        for other in [n + 100, n + 200, n + 500, n + 1000] {
            if other <= 1000 {
                assert!(!same_length(a, &others[other]), "same_length of two texts with {n} and {other} bytes should be false");
            }
        }
    }
}

#[test]
fn lengths_are_counted_in_bytes() {
    let (short, accent) = (String::from("no"), String::from("é"));
    assert!(same_length(&short, &accent), "same_length(\"no\", \"é\") should be true, because é takes two bytes");
    assert_eq!(total_length(&list(&["café", "né"])), 8, "total_length([\"café\", \"né\"])");
    assert_eq!(count_longer(&list(&["né", "no"]), 2), 1, "count_longer([\"né\", \"no\"], 2)");
}

#[test]
fn spaces_and_other_signs_count_too() {
    let words = list(&[" at ", "sea\n", "a\0b", "\tno"]);
    assert!(same_length(&words[0], &words[1]), "same_length(\" at \", \"sea\\n\") should be true");
    assert!(!same_length(&words[0], &String::from("at")), "same_length(\" at \", \"at\") should be false");
    assert!(same_length(&words[2], &String::from("sea")), "same_length(\"a\\0b\", \"sea\") should be true");
    assert_eq!(total_length(&words), 14, "total_length([\" at \", \"sea\\n\", \"a\\0b\", \"\\tno\"])");
    assert_eq!(count_longer(&words, 3), 2, "count_longer([\" at \", \"sea\\n\", \"a\\0b\", \"\\tno\"], 3)");
    assert_eq!(count_longer(&words, 2), 4, "count_longer([\" at \", \"sea\\n\", \"a\\0b\", \"\\tno\"], 2)");
}

#[test]
fn spare_room_does_not_count() {
    let mut roomy = String::with_capacity(500); // a text may have room to grow
    roomy.push_str("boat");
    assert!(same_length(&roomy, &String::from("tide")), "same_length(\"boat\", \"tide\") should be true, also if \"boat\" has room to grow");
    let words = vec![roomy, String::from("at")];
    assert_eq!(total_length(&words), 6, "total_length([\"boat\", \"at\"]), where \"boat\" has room to grow");
    assert_eq!(count_longer(&words, 4), 0, "count_longer([\"boat\", \"at\"], 4), where \"boat\" has room to grow");
}

#[test]
fn total_length_adds_up_all_words() {
    assert_eq!(total_length(&list(&["boat", "at", "sea"])), 9, "total_length([\"boat\", \"at\", \"sea\"])");
    assert_eq!(total_length(&list(&["boat"])), 4, "total_length([\"boat\"])");
    assert_eq!(total_length(&list(&["", "a b", ""])), 3, "total_length([\"\", \"a b\", \"\"])");
}

#[test]
fn total_length_of_nothing_is_0() {
    assert_eq!(total_length(&vec![]), 0, "total_length([])");
}

#[test]
fn total_length_works_for_every_size() {
    let (mut words, mut sum) = (Vec::new(), 0);
    for i in 0..1000 {
        words.push("y".repeat(i * 37 % 1001));
        sum += i * 37 % 1001;
        if i < 320 || i == 999 {
            assert_eq!(total_length(&words), sum, "total_length of {} words", words.len());
        }
    }
    let long = vec!["z".repeat(1000); 1000];
    assert_eq!(total_length(&long), 1_000_000, "total_length of 1000 words with 1000 bytes each");
}

#[test]
fn count_longer_leaves_out_the_limit_itself() {
    let words = list(&["boat", "at", "sea"]);
    assert_eq!(count_longer(&words, 3), 1, "count_longer([\"boat\", \"at\", \"sea\"], 3)");
    assert_eq!(count_longer(&words, 2), 2, "count_longer([\"boat\", \"at\", \"sea\"], 2)");
    assert_eq!(count_longer(&words, 4), 0, "count_longer([\"boat\", \"at\", \"sea\"], 4)");
    assert_eq!(count_longer(&words, 0), 3, "count_longer([\"boat\", \"at\", \"sea\"], 0)");
}

#[test]
fn count_longer_of_nothing_is_0() {
    assert_eq!(count_longer(&vec![], 0), 0, "count_longer([], 0)");
    assert_eq!(count_longer(&list(&["", ""]), 0), 0, "count_longer([\"\", \"\"], 0)");
}

#[test]
fn count_longer_works_for_every_limit() {
    let words = mixed(1000)[..1000].to_vec(); // 1000 words, nearly all of a different length
    for limit in (0..=320).chain([500, 998, 999, 1000]) {
        let expected = words.iter().filter(|word| word.len() > limit).count();
        assert_eq!(count_longer(&words, limit), expected, "count_longer of 1000 words with up to 1000 bytes, and the limit {limit}");
    }
}

#[test]
fn count_longer_works_for_every_size() {
    let mut words = Vec::new();
    for size in 1..=1000 {
        words.push(String::from("harbour"));
        if size <= 320 || size == 1000 {
            assert_eq!(count_longer(&words, 6), size, "count_longer of {size} words with 7 bytes, and the limit 6");
        }
    }
}

#[test]
fn asking_again_gives_the_same_answer() {
    let words = list(&["boat", "at", "sea"]);
    for round in ["first", "second", "third"] {
        assert_eq!(total_length(&words), 9, "total_length([\"boat\", \"at\", \"sea\"]), {round} time");
        assert_eq!(count_longer(&words, 2), 2, "count_longer([\"boat\", \"at\", \"sea\"], 2), {round} time");
    }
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
            assert_eq!(longest(&words), "harbour", "longest of {size} texts, where \"harbour\" is at position {position}");
        }
    }
    let words = mixed(1000)[..1000].to_vec();
    assert_eq!(longest(&words).len(), words.iter().map(|word| word.len()).max().unwrap(), "the length of the longest of 1000 texts with up to 1000 bytes");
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
            assert_eq!(report(words.clone()), format!("{expected}(longest: {found})"), "report of {size} texts");
        }
    }
}
