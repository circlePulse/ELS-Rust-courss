pub fn split_heavy(parcels: Vec<i32>) -> Vec<i32> {
    let mut result: Vec<i32> = Vec::new();
    let mut extra: Vec<i32> = Vec::new();
    for parcel in parcels {
        if parcel > 20 {
            result.push(parcel - parcel / 2);
            extra.push(parcel / 2);
        } else {
            result.push(parcel);
        }
    }
    for parcel in extra {
        result.push(parcel);
    }
    result
}
