mod track;
use exercise::{rename, sell};
use std::collections::HashMap;

fn crews() -> HashMap<String, Vec<String>> {
    let entries: [(&str, &[&str]); 5] = [("Alma", &["Ada", "Bo"]), ("Cleo", &["Cy"]), ("Dora", &[]), ("Zoë", &["Ada", "Ada", ""]), ("", &["Eve"])];
    entries.iter().map(|(boat, crew)| (boat.to_string(), crew.iter().map(|name| name.to_string()).collect())).collect()
}

#[test]
fn rename_moves_the_crew_to_the_new_name() {
    for old in ["Alma", "Cleo", "Dora", "Zoë", ""] {
        for new in ["Bella", "alma", "Alma 2", " "] {
            let mut map = crews();
            let renamed: bool = rename(&mut map, old, new);
            assert!(renamed, "rename from {old:?} to {new:?} should return true");
            let mut expected = crews();
            let crew = expected.remove(old).unwrap();
            expected.insert(new.to_string(), crew);
            assert_eq!(map, expected, "the map after rename from {old:?} to {new:?}");
        }
    }
}

#[test]
fn rename_of_an_unknown_boat_changes_nothing() {
    for (old, new) in [("Bella", "Eva"), ("alma", "Eva"), ("Bella", "Alma"), ("Bella", "Bella")] {
        let mut map = crews();
        assert!(!rename(&mut map, old, new), "rename from {old:?} to {new:?} should return false, because {old:?} isn't in the map");
        assert_eq!(map, crews(), "the map after rename from {old:?}, which isn't in it, to {new:?}");
    }
    assert!(!rename(&mut HashMap::new(), "Alma", "Bella"), "rename in an empty map should return false");
}

#[test]
fn rename_to_a_name_that_is_taken_changes_nothing() {
    for (old, new) in [("Alma", "Cleo"), ("Cleo", "Dora"), ("Dora", "Alma"), ("Alma", ""), ("Alma", "Alma"), ("Dora", "Dora")] {
        let mut map = crews();
        assert!(!rename(&mut map, old, new), "rename from {old:?} to {new:?} should return false, because {new:?} is taken");
        assert_eq!(map, crews(), "the map after rename from {old:?} to {new:?}, which is taken");
    }
}

#[test]
fn rename_does_not_clone_the_crew() {
    let mut map = crews();
    let (first, last) = (track::follow(&map["Alma"][0]), track::follow(&map["Alma"][1]));
    assert!(rename(&mut map, "Alma", "Bella"), "rename from \"Alma\" to \"Bella\" should return true");
    let crew = map.get("Bella").expect("After the rename, \"Bella\" should be in the map.");
    assert_eq!(crew, &["Ada", "Bo"], "the crew of \"Bella\", which was \"Alma\" before");
    assert!(first.is(&crew[0]) && last.is(&crew[1]), "The crew was cloned. Move the original Vec to the new name.");
}

fn stock() -> HashMap<String, u32> {
    [("rope", 5), ("lamp", 1), ("sail", 0), ("nail", 1000)].map(|(name, left)| (name.to_string(), left)).into()
}

#[test]
fn sell_reduces_the_stock() {
    for (name, amount, left) in [("rope", 2, 3), ("rope", 1, 4), ("nail", 1, 999), ("nail", 600, 400), ("rope", 4, 1)] {
        let mut map = stock();
        let sold: bool = sell(&mut map, name, amount);
        assert!(sold, "sell {amount} of {name:?} should return true, because there are enough");
        let mut expected = stock();
        expected.insert(name.to_string(), left);
        assert_eq!(map, expected, "the stock after selling {amount} of {name:?}");
    }
}

#[test]
fn sell_all_of_an_item() {
    for (name, all) in [("rope", 5), ("lamp", 1), ("nail", 1000)] {
        let mut map = stock();
        assert!(sell(&mut map, name, all), "sell {all} of {name:?} should return true, because there are exactly {all}");
        assert_eq!(map.get(name), Some(&0), "the stock of {name:?} after all {all} were sold");
        assert!(!sell(&mut map, name, 1), "sell 1 of {name:?} should return false after all were sold");
    }
}

#[test]
fn sell_too_many_changes_nothing() {
    for (name, amount) in [("rope", 6), ("rope", 1000), ("lamp", 2), ("sail", 1), ("nail", 1001), ("rope", 3_000_000_000), ("sail", u32::MAX)] {
        let mut map = stock();
        assert!(!sell(&mut map, name, amount), "sell {amount} of {name:?} should return false, because there aren't enough");
        assert_eq!(map, stock(), "the stock after trying to sell {amount} of {name:?}, which is too many");
    }
}

#[test]
fn sell_an_unknown_item_changes_nothing() {
    for name in ["Rope", "ropes", "", "anchor"] {
        let mut map = stock();
        assert!(!sell(&mut map, name, 1), "sell 1 of {name:?} should return false, because it isn't in the map");
        assert_eq!(map, stock(), "the stock after trying to sell {name:?}, which isn't in it");
    }
}

#[test]
fn sell_several_times() {
    let mut map = stock();
    for left in [3, 1] {
        assert!(sell(&mut map, "rope", 2), "sell 2 of \"rope\" should return true as long as there are enough");
        assert_eq!(map["rope"], left, "the stock of \"rope\" after selling 2 more");
    }
    assert!(!sell(&mut map, "rope", 2), "sell 2 of \"rope\" should return false when only 1 is left");
    assert_eq!(map["rope"], 1, "the stock of \"rope\" after trying to sell 2, when 1 is left");
}
