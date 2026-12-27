use exercise::parking_fee;

#[test]
fn half_an_hour_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn after_that_the_first_hour_costs_3() {
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
}

#[test]
fn every_started_hour_counts() {
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(120), 6);
    assert_eq!(parking_fee(121), 9);
}

#[test]
fn a_day_costs_20_at_most() {
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1400), 20);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}
