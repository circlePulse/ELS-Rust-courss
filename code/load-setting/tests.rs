use exercise::{load, save, SettingError};
use std::fs;
use std::io;

/// A folder of its own for each test, because tests run at the same time.
fn folder(name: &str) -> String {
    let _ = fs::remove_dir_all(name);
    fs::create_dir(name).unwrap();
    name.to_string()
}

#[test]
fn from_converts_both_errors() {
    let error = SettingError::from("x".parse::<u32>().unwrap_err());
    assert!(matches!(error, SettingError::NotANumber(_)), "SettingError::from with a ParseIntError returned {error:?}");
    assert_eq!(error.to_string(), "not a number: invalid digit found in string", "the message of the converted ParseIntError");
    let error = SettingError::from("".parse::<u32>().unwrap_err());
    assert_eq!(error.to_string(), "not a number: cannot parse integer from empty string", "the message of the converted ParseIntError for an empty string");
    let error = SettingError::from(io::Error::new(io::ErrorKind::NotFound, "gone"));
    assert!(matches!(error, SettingError::File(_)), "SettingError::from with an io::Error returned {error:?}");
    assert_eq!(error.to_string(), "file error: gone", "the message of the converted io::Error");
}

#[test]
fn load_reads_the_value() {
    let path = folder("reads") + "/brightness.txt";
    for value in 0..=100 {
        for text in [format!("{value}\n"), format!("{value}"), format!("  {value} \n\n")] {
            fs::write(&path, &text).unwrap();
            let result: Result<u32, SettingError> = load(&path);
            assert!(matches!(result, Ok(number) if number == value), "load with a file that contains {text:?} returned {result:?}");
            assert_eq!(fs::read_to_string(&path).unwrap(), text, "the file after load");
        }
    }
}

#[test]
fn load_checks_the_range() {
    let path = folder("range") + "/brightness.txt";
    for value in [101, 102, 200, 255, 256, 300, 356, 1000, u32::MAX] {
        fs::write(&path, format!("{value}\n")).unwrap();
        let result = load(&path);
        assert!(matches!(result, Err(SettingError::TooLarge(number)) if number == value), "load with a file that contains {value} returned {result:?}");
    }
}

#[test]
fn load_needs_a_number() {
    let path = folder("number") + "/brightness.txt";
    for text in ["bright\n", "", "\n", "-5\n", "5 0\n", "40\n50\n", "50%\n", "4294967296\n"] {
        fs::write(&path, text).unwrap();
        let expected = text.trim().parse::<u32>().unwrap_err();
        let result = load(&path);
        assert!(matches!(&result, Err(SettingError::NotANumber(error)) if *error == expected), "load with a file that contains {text:?} returned {result:?}, but it should be NotANumber({expected:?})");
    }
}

#[test]
fn load_needs_a_file() {
    let place = folder("file");
    let result = load(&(place.clone() + "/missing.txt"));
    assert!(matches!(&result, Err(SettingError::File(error)) if error.kind() == io::ErrorKind::NotFound), "load with a file that doesn't exist returned {result:?}");
    let result = load(&place);
    assert!(matches!(result, Err(SettingError::File(_))), "load with a folder as the path returned {result:?}");
    fs::write(place.clone() + "/bytes.txt", [255, 254]).unwrap();
    let result = load(&(place + "/bytes.txt"));
    assert!(matches!(result, Err(SettingError::File(_))), "load with a file that isn't valid UTF-8 returned {result:?}");
}

#[test]
fn save_writes_the_value() {
    let path = folder("writes") + "/brightness.txt";
    for value in [40, 0, 100, 7, 99] {
        let result: Result<(), SettingError> = save(&path, value);
        assert!(result.is_ok(), "save({value}) returned {result:?}");
        assert_eq!(fs::read_to_string(&path).unwrap(), format!("{value}\n"), "the file after save({value})");
        let result = load(&path);
        assert!(matches!(result, Ok(number) if number == value), "load after save({value}) returned {result:?}");
    }
}

#[test]
fn save_refuses_a_value_above_100() {
    let place = folder("above");
    let (path, new) = (format!("{place}/brightness.txt"), format!("{place}/new.txt"));
    fs::write(&path, "40\n").unwrap();
    for value in [101, 255, 256, 300, u32::MAX] {
        for path in [&path, &new] {
            let result = save(path, value);
            assert!(matches!(result, Err(SettingError::TooLarge(number)) if number == value), "save({value}) returned {result:?}");
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), "40\n", "the file after save({value}), which should return an error");
        assert!(!fs::exists(&new).unwrap(), "save({value}) should return an error and not create the file");
    }
}

#[test]
fn save_returns_an_error_of_the_file() {
    let place = folder("saves");
    for path in [place.clone(), place + "/missing/brightness.txt"] {
        let result = save(&path, 40);
        assert!(matches!(result, Err(SettingError::File(_))), "save with the path {path:?}, where no file can be written, returned {result:?}");
    }
}
