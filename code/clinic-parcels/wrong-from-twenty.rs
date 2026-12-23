pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] >= 20 {
            let half = parcels[i] / 2;
            parcels[i] -= half;
            parcels.push(half);
        }
    }
    parcels
}
