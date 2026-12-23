pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for parcel in &parcels {
        if *parcel > 20 {
            parcels.push(*parcel / 2);
        }
    }
    parcels
}
