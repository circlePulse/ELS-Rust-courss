use exercise::parking_fee;

#[test]
fn half_an_hour_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn the_first_hour_costs_3() {
    assert_eq!(parking_fee(31), 3);
}

#[test]
fn the_second_hour_costs_6() {
    assert_eq!(parking_fee(61), 6);
}

#[test]
fn a_day_costs_20_at_most() {
    assert_eq!(parking_fee(350), 18);
    assert_eq!(parking_fee(400), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}
