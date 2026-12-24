pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut extra: Vec<i32> = Vec::new();
    for parcel in &mut parcels {
        if *parcel > 20 {
            let half = *parcel / 2;
            *parcel -= half;
            extra.push(half);
        }
    }
    for parcel in extra {
        parcels.push(parcel);
    }
    parcels
}
