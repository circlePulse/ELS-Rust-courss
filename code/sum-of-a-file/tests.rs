use exercise::{total_weight, TooHeavy};
use std::error::Error;
use std::fs;
use std::io;
use std::num::ParseIntError;

fn file_with(text: &str) -> Result<u32, Box<dyn Error>> {
    fs::write("parcels.txt", text).unwrap();
    total_weight("parcels.txt")
}

#[test]
fn total_weight_adds_the_numbers() {
    for (text, expected) in [("", 0), ("7", 7), ("7\n", 7), ("40\n15\n", 55), ("0\n0\n0\n", 0), ("  12 \n3\n 4\n", 19), ("1000\n", 1000), ("999\n1\n", 1000), ("1\n999", 1000), ("250\n250\n250\n250\n", 1000), ("300\n255\n1\n", 556)] {
        match file_with(text) {
            Ok(sum) => assert_eq!(sum, expected, "total_weight() with a file that contains {text:?}"),
            Err(error) => panic!("total_weight() with a file that contains {text:?} returned the error {error:?}"),
        }
    }
}

#[test]
fn total_weight_uses_the_path() {
    fs::write("one.txt", "1\n").unwrap();
    fs::write("two.txt", "2\n").unwrap();
    assert_eq!(total_weight("two.txt").ok(), Some(2), "total_weight(\"two.txt\")");
    assert_eq!(total_weight("one.txt").ok(), Some(1), "total_weight(\"one.txt\")");
}

#[test]
fn total_weight_returns_the_error_for_a_missing_file() {
    let Err(error) = total_weight("missing.txt") else { panic!("total_weight() with a missing file should return an error") };
    let Some(error) = error.downcast_ref::<io::Error>() else { panic!("total_weight() with a missing file should return the io::Error in the box, not {error:?}") };
    assert_eq!(error.kind(), io::ErrorKind::NotFound, "the kind of the error for a missing file");
}

#[test]
fn total_weight_returns_the_error_of_parse() {
    for (text, wrong) in [("ten\n", "ten"), ("4\nx\n", "x"), ("4\n\n5\n", ""), ("5\n\n", ""), ("-3\n", "-3"), ("4 5\n", "4 5"), ("1.5", "1.5")] {
        let Err(error) = file_with(text) else { panic!("total_weight() with a file that contains {text:?} should return an error") };
        let expected = wrong.parse::<u32>().unwrap_err();
        assert_eq!(error.downcast_ref::<ParseIntError>(), Some(&expected), "the ParseIntError in the box, with a file that contains {text:?}");
    }
}

#[test]
fn total_weight_returns_too_heavy_above_1000() {
    for (text, sum) in [("1001\n", 1001), ("1000\n1\n", 1001), ("600\n600\n600\n", 1800), ("5\n2000000\n5\n", 2_000_010)] {
        let Err(error) = file_with(text) else { panic!("total_weight() with a file that contains {text:?} should return an error") };
        let Some(TooHeavy(found)) = error.downcast_ref::<TooHeavy>() else { panic!("total_weight() with a file that contains {text:?} should return a TooHeavy in the box, not {error:?}") };
        assert_eq!(*found, sum, "the number in TooHeavy, with a file that contains {text:?}");
    }
}

#[test]
fn too_heavy_is_an_error_with_a_message() {
    for kilos in [1001, 1200, 40_000] {
        let error: Box<dyn Error> = Box::new(TooHeavy(kilos));
        assert_eq!(error.to_string(), format!("{kilos} kg is more than 1000 kg"), "the message of TooHeavy({kilos})");
    }
}
