mod track;
use exercise::Locker;

#[test]
fn new_locker_is_empty() {
    let mut locker = Locker::new();
    assert_eq!(locker.describe(), "The locker is empty.", "describe for a new locker");
    assert_eq!(locker.take_out(), None, "take_out for a new locker");
}

#[test]
fn put_into_an_empty_locker() {
    for item in ["umbrella", "", " ", "{item}", "Zoë's coat", "two\nlines"] {
        let mut locker = Locker::new();
        let result: Option<String> = locker.put(item.to_string());
        assert_eq!(result, None, "the result of put({item:?}) for an empty locker");
        assert_eq!(locker.describe(), format!("Inside: {item}"), "describe after put({item:?})");
    }
}

#[test]
fn put_into_a_full_locker_returns_the_new_item() {
    for first in ["umbrella", ""] {
        let mut locker = Locker::new();
        locker.put(first.to_string());
        for item in ["bag", "hat", "", "umbrella"] {
            assert_eq!(locker.put(item.to_string()), Some(item.to_string()), "the result of put({item:?}) when {first:?} is inside");
            assert_eq!(locker.describe(), format!("Inside: {first}"), "describe after put({item:?}) was refused");
        }
        assert_eq!(locker.take_out(), Some(first.to_string()), "take_out after put was refused");
    }
}

#[test]
fn describe_only_reads() {
    let mut locker = Locker::new();
    locker.put(String::from("umbrella"));
    let shared = &locker;
    let text: String = shared.describe();
    assert_eq!((text.as_str(), shared.describe().as_str()), ("Inside: umbrella", "Inside: umbrella"), "describe, called twice");
    assert_eq!(locker.take_out(), Some(String::from("umbrella")), "take_out after describe");
}

#[test]
fn take_out_empties_the_locker() {
    let mut locker = Locker::new();
    for item in ["umbrella", "", "bag", "bag"] {
        locker.put(item.to_string());
        let taken: Option<String> = locker.take_out();
        assert_eq!(taken, Some(item.to_string()), "take_out after put({item:?})");
        assert_eq!(locker.describe(), "The locker is empty.", "describe after take_out");
        assert_eq!(locker.take_out(), None, "a second take_out");
    }
}

#[test]
fn put_and_take_out_move_the_original_string() {
    let umbrella = String::from("umbrella");
    let bag = String::from("bag");
    let (first, second) = (track::follow(&umbrella), track::follow(&bag));
    let mut locker = Locker::new();
    locker.put(umbrella);
    let refused = locker.put(bag).expect("put should return the new item, because the locker is full");
    assert_eq!(refused, "bag", "the result of put(\"bag\") when the umbrella is inside");
    assert!(second.is(&refused), "put returned a copy of the item. It should return the original String.");
    let taken = locker.take_out().expect("take_out should return the umbrella");
    assert_eq!(taken, "umbrella", "take_out after put(\"bag\") was refused");
    assert!(first.is(&taken), "take_out returned a copy. It should return the original String.");
}
