pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut i = 0;
    while i < parcels.len() {
        if parcels[i] > 20 {
            let half = parcels[i] / 2;
            parcels[i] -= half;
            parcels.push(half);
        }
        i += 1;
    }
    parcels
}
