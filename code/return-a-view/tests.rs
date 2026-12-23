use exercise::{count_about, fields, file_name, first_word, longest_word};

#[test]
fn first_word_finds_the_first_word() {
    let word: &str = first_word("high tide at noon");
    assert_eq!(word, "high", "first_word(\"high tide at noon\")");
    assert_eq!(first_word("tide"), "tide", "first_word(\"tide\")");
    assert_eq!(first_word("a b"), "a", "first_word(\"a b\")");
    assert_eq!(first_word("Zoë's boat"), "Zoë's", "first_word(\"Zoë's boat\")");
    assert_eq!(first_word("7,5 metres"), "7,5", "first_word(\"7,5 metres\")");
}

#[test]
fn first_word_ignores_spaces_around_it() {
    assert_eq!(first_word("   high   tide"), "high", "first_word(\"   high   tide\")");
    assert_eq!(first_word("tide "), "tide", "first_word(\"tide \")");
    assert_eq!(first_word(" tide"), "tide", "first_word(\" tide\")");
}

#[test]
fn first_word_can_be_empty() {
    assert_eq!(first_word(""), "", "first_word(\"\")");
    assert_eq!(first_word("   "), "", "first_word of three spaces");
}

#[test]
fn first_word_works_for_every_length() {
    for length in (1..=320).chain([500, 1000]) {
        let word = "tide!".repeat(length)[..length].to_string();
        let text = format!("{}{word} and so on", " ".repeat(length % 7));
        assert_eq!(first_word(&text), word, "first_word of a text whose first word has {length} letters");
        assert_eq!(first_word(&word), word, "first_word of a single word with {length} letters");
    }
}

#[test]
fn longest_word_finds_the_longest() {
    let word: &str = longest_word("the harbour is calm");
    assert_eq!(word, "harbour", "longest_word(\"the harbour is calm\")");
    assert_eq!(longest_word("harbour is calm"), "harbour", "longest_word(\"harbour is calm\")");
    assert_eq!(longest_word("calm is the harbour"), "harbour", "longest_word(\"calm is the harbour\")");
    assert_eq!(longest_word("  the   harbour  "), "harbour", "longest_word(\"  the   harbour  \")");
}

#[test]
fn longest_word_gives_the_first_of_several() {
    assert_eq!(longest_word("at boat sail tide"), "boat", "longest_word(\"at boat sail tide\")");
    assert_eq!(longest_word("b a"), "b", "longest_word(\"b a\")");
}

#[test]
fn longest_word_can_be_empty() {
    assert_eq!(longest_word(""), "", "longest_word(\"\")");
    assert_eq!(longest_word("  "), "", "longest_word of two spaces");
}

#[test]
fn longest_word_counts_bytes() {
    assert_eq!(longest_word("abc éé"), "éé", "longest_word(\"abc éé\"), because éé takes four bytes");
}

#[test]
fn longest_word_works_everywhere() {
    for size in (1..=130).chain([255, 256, 300]) {
        for place in [0, size / 2, size - 1] {
            let words: Vec<&str> = (0..size).map(|i| if i == place { "harbour" } else { "tide" }).collect();
            assert_eq!(longest_word(&words.join(" ")), "harbour", "longest_word of {size} words, with the longest at place {place}");
        }
        let long = "ab".repeat(size);
        assert_eq!(longest_word(&format!("at {long} is x{long}")), format!("x{long}"), "longest_word with a word of {} letters", 2 * size + 1);
    }
}

#[test]
fn count_about_counts_lines() {
    let log = "high tide at noon\n# tide table\nAlma is late\nlow tide, tide turns\n";
    assert_eq!(count_about(log, "tide"), 2, "count_about({log:?}, \"tide\")");
    assert_eq!(count_about(log, "Alma"), 1, "count_about({log:?}, \"Alma\")");
    assert_eq!(count_about(log, "boat"), 0, "count_about({log:?}, \"boat\")");
    assert_eq!(count_about(log, "table"), 0, "count_about({log:?}, \"table\")");
    assert_eq!(count_about(log, "low tide"), 1, "count_about({log:?}, \"low tide\")");
}

#[test]
fn count_about_knows_a_note_by_its_first_character() {
    assert_eq!(count_about("tide\n#tide\n #tide\ntide #1", "tide"), 3, "count_about(\"tide\\n#tide\\n #tide\\ntide #1\", \"tide\")");
    assert_eq!(count_about("a # b\n# a", "#"), 1, "count_about(\"a # b\\n# a\", \"#\")");
}

#[test]
fn count_about_takes_the_word_as_it_is() {
    assert_eq!(count_about("Tide\ntide\ntides\nTIDE", "tide"), 2, "count_about(\"Tide\\ntide\\ntides\\nTIDE\", \"tide\")");
    assert_eq!(count_about("Zoë\nZoe", "Zoë"), 1, "count_about(\"Zoë\\nZoe\", \"Zoë\")");
    assert_eq!(count_about("high\ntide", "h\nt"), 0, "a word is never found across two lines");
}

#[test]
fn count_about_works_for_every_size() {
    assert_eq!(count_about("", "tide"), 0, "count_about(\"\", \"tide\")");
    assert_eq!(count_about("\n\n", "tide"), 0, "count_about(\"\\n\\n\", \"tide\")");
    assert_eq!(count_about("\n\ntide", "tide"), 1, "count_about(\"\\n\\ntide\", \"tide\")");
    for size in (1..=300).chain([500, 1000]) {
        let same = vec!["tide"; size].join("\n");
        assert_eq!(count_about(&same, "tide"), size, "count_about for {size} lines that all say tide");
        let mixed: Vec<&str> = (0..size).map(|i| ["sea", "a tide", "# tide", "tide b"][i % 4]).collect();
        let expected = (0..size).filter(|i| i % 4 == 1 || i % 4 == 3).count();
        assert_eq!(count_about(&mixed.join("\n"), "tide"), expected, "count_about for {size} mixed lines");
    }
}

#[test]
fn fields_gives_a_list_of_texts() {
    let list: Vec<String> = fields("Alma, 7.5, dark blue");
    assert_eq!(list, ["Alma", "7.5", "dark blue"], "fields(\"Alma, 7.5, dark blue\")");
    assert_eq!(fields("a,b"), ["a", "b"], "fields(\"a,b\")");
    assert_eq!(fields("  Zoë  ,x  y "), ["Zoë", "x  y"], "fields(\"  Zoë  ,x  y \")");
}

#[test]
fn fields_keeps_empty_ones() {
    assert_eq!(fields("a,,b"), ["a", "", "b"], "fields(\"a,,b\")");
    assert_eq!(fields(", ,"), ["", "", ""], "fields(\", ,\")");
    assert_eq!(fields("a,"), ["a", ""], "fields(\"a,\")");
    assert_eq!(fields(""), [""], "fields(\"\")");
    assert_eq!(fields("Alma"), ["Alma"], "fields(\"Alma\")");
}

#[test]
fn fields_works_for_every_size() {
    for size in (1..=300).chain([500, 1000]) {
        let expected: Vec<String> = (0..size).map(|i| format!("n{}", i * 7)).collect();
        assert_eq!(fields(&expected.join(" , ")), expected, "fields of a line with {size} fields");
        let long = "x".repeat(size);
        assert_eq!(fields(&format!(" {long},{long} ")), [long.clone(), long], "fields of a line with two fields of {size} letters");
    }
}

#[test]
fn file_name_follows_the_rules() {
    let name: String = file_name(" Harbour Map ");
    assert_eq!(name, "harbour-map.txt", "file_name(\" Harbour Map \")");
    assert_eq!(file_name("tides"), "tides.txt", "file_name(\"tides\")");
    assert_eq!(file_name("Old Map 7"), "old-map-7.txt", "file_name(\"Old Map 7\")");
    assert_eq!(file_name("Élan Vital"), "élan-vital.txt", "file_name(\"Élan Vital\")");
}

#[test]
fn file_name_adds_the_ending_only_once() {
    assert_eq!(file_name("Tides.txt"), "tides.txt", "file_name(\"Tides.txt\")");
    assert_eq!(file_name(" Tide Table.TXT "), "tide-table.txt", "file_name(\" Tide Table.TXT \")");
    assert_eq!(file_name("txt"), "txt.txt", "file_name(\"txt\")");
    assert_eq!(file_name("a.txt b"), "a.txt-b.txt", "file_name(\"a.txt b\")");
    assert_eq!(file_name("map.txt.txt"), "map.txt.txt", "file_name(\"map.txt.txt\")");
}

#[test]
fn file_name_keeps_every_space_inside() {
    assert_eq!(file_name("a  b"), "a--b.txt", "file_name(\"a  b\"), with two spaces");
    assert_eq!(file_name("a - b"), "a---b.txt", "file_name(\"a - b\")");
    assert_eq!(file_name("-a-"), "-a-.txt", "file_name(\"-a-\")");
    for length in (1..=300).chain([500, 1000]) {
        let title = "Ab c".repeat(length)[..length].trim().to_string();
        let expected = title.to_lowercase().replace(' ', "-") + ".txt";
        assert_eq!(file_name(&title), expected, "file_name({title:?})");
    }
}
