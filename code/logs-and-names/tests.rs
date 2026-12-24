use exercise::{count_about, file_name};

#[test]
fn count_about_counts_lines() {
    let log = "high tide at noon\n# tide table\nAlma is late\nlow tide, tide turns\n";
    assert_eq!(count_about(log, "tide"), 2, "count_about({log:?}, \"tide\")");
    assert_eq!(count_about(log, "Alma"), 1, "count_about({log:?}, \"Alma\")");
    assert_eq!(count_about(log, "boat"), 0, "count_about({log:?}, \"boat\")");
    assert_eq!(count_about(log, "table"), 0, "count_about({log:?}, \"table\")");
}

#[test]
fn count_about_knows_a_note_by_its_first_character() {
    assert_eq!(count_about("tide\n#tide\n #tide\ntide #1", "tide"), 3, "count_about(\"tide\\n#tide\\n #tide\\ntide #1\", \"tide\")");
    assert_eq!(count_about("a # b\n# a", "#"), 1, "count_about(\"a # b\\n# a\", \"#\")");
    assert_eq!(count_about("ëb and tide\n# tide", "tide"), 1, "count_about(\"ëb and tide\\n# tide\", \"tide\")");
}

#[test]
fn count_about_takes_the_word_as_it_is() {
    assert_eq!(count_about("Tide\ntide\ntides\nTIDE", "tide"), 2, "count_about(\"Tide\\ntide\\ntides\\nTIDE\", \"tide\")");
    assert_eq!(count_about("Zoë\nZoe", "Zoë"), 1, "count_about(\"Zoë\\nZoe\", \"Zoë\")");
    assert_eq!(count_about("(tide)\nebb-tide, 7,5", "tide"), 2, "count_about(\"(tide)\\nebb-tide, 7,5\", \"tide\")");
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
fn file_name_follows_the_rules() {
    let name: String = file_name(" Harbour Map ");
    assert_eq!(name, "harbour-map.txt", "file_name(\" Harbour Map \")");
    assert_eq!(file_name("tides"), "tides.txt", "file_name(\"tides\")");
    assert_eq!(file_name("Old Map 7"), "old-map-7.txt", "file_name(\"Old Map 7\")");
    assert_eq!(file_name("Élan Vital"), "élan-vital.txt", "file_name(\"Élan Vital\")");
    assert_eq!(file_name("Zoë 12"), "zoë-12.txt", "file_name(\"Zoë 12\")");
    assert_eq!(file_name("Zoë's Map!"), "zoë's-map!.txt", "file_name(\"Zoë's Map!\")");
}

#[test]
fn file_name_adds_the_ending_only_once() {
    assert_eq!(file_name("Tides.txt"), "tides.txt", "file_name(\"Tides.txt\")");
    assert_eq!(file_name(" Tide Table.TXT "), "tide-table.txt", "file_name(\" Tide Table.TXT \")");
    assert_eq!(file_name("txt"), "txt.txt", "file_name(\"txt\")");
    assert_eq!(file_name(".TXT"), ".txt", "file_name(\".TXT\")");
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
