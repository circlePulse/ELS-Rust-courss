pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for parcel in &mut parcels.clone() {
        if *parcel > 20 {
            let half = *parcel / 2;
            *parcel -= half;
            parcels.push(half);
        }
    }
    parcels
}
