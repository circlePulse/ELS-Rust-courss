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
fn six_hours_cost_18() {
    assert_eq!(parking_fee(360), 18);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}

#[test]
fn a_whole_day_is_allowed() {
    assert!(parking_fee(1440) > 0);
}
