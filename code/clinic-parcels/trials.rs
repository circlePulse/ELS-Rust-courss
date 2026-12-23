// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: remembers the length first
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let count = parcels.len();
    let mut i = 0;
    while i < count {
        if parcels[i] > 20 {
            let half = parcels[i] / 2;
            parcels[i] = parcels[i] - half;
            parcels.push(half);
        }
        i += 1;
    }
    parcels
}

// === accept: goes through a clone and changes the list by position
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let before = parcels.clone();
    let mut i = 0;
    for parcel in &before {
        if *parcel > 20 {
            parcels[i] -= parcel / 2;
            parcels.push(parcel / 2);
        }
        i += 1;
    }
    parcels
}

// === accept: first the new parcels, then the old ones
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let count = parcels.len();
    for i in 0..count {
        if parcels[i] > 20 {
            parcels.push(parcels[i] / 2);
        }
    }
    for i in 0..count {
        if parcels[i] > 20 {
            parcels[i] -= parcels[i] / 2;
        }
    }
    parcels
}

// === accept: append
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut extra = vec![];
    for parcel in parcels.iter_mut() {
        if *parcel > 20 {
            let half = *parcel / 2;
            extra.push(half);
            *parcel -= half;
        }
    }
    parcels.append(&mut extra);
    parcels
}

// === accept: extend
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut extra: Vec<i32> = Vec::new();
    for parcel in &mut parcels {
        if *parcel > 20 {
            extra.push(*parcel / 2);
            *parcel = *parcel - *parcel / 2;
        }
    }
    parcels.extend(extra);
    parcels
}

// === accept: reads the second list by reference
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut extra = Vec::new();
    for parcel in &mut parcels {
        if *parcel > 20 {
            let half = *parcel / 2;
            *parcel -= half;
            extra.push(half);
        }
    }
    for parcel in &extra {
        parcels.push(*parcel);
    }
    parcels
}

// === accept: asks a helper that borrows for a moment
fn split_at(parcels: &mut Vec<i32>, i: usize) {
    if parcels[i] > 20 {
        let half = parcels[i] / 2;
        parcels[i] -= half;
        parcels.push(half);
    }
}

pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        split_at(&mut parcels, i);
    }
    parcels
}

// === accept: a loan inside of the round
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        let parcel = &mut parcels[i];
        if *parcel > 20 {
            let half = *parcel / 2;
            *parcel -= half;
            parcels.push(half);
        }
    }
    parcels
}

// === accept: says it the other way round
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] <= 20 {
            continue;
        }
        let whole = parcels[i];
        parcels[i] = (whole + 1) / 2;
        parcels.push(whole / 2);
    }
    parcels
}

// === accept: two chains
pub fn split_heavy(parcels: Vec<i32>) -> Vec<i32> {
    let extra = parcels.iter().filter(|p| **p > 20).map(|p| p / 2);
    let rest = parcels.iter().map(|p| if *p > 20 { p - p / 2 } else { *p });
    rest.chain(extra).collect()
}

// === accept: remembers the positions of the heavy ones
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut heavy = Vec::new();
    for i in 0..parcels.len() {
        if parcels[i] > 20 {
            heavy.push(i);
        }
    }
    for i in heavy {
        let half = parcels[i] / 2;
        parcels[i] -= half;
        parcels.push(half);
    }
    parcels
}

// === reject: changes nothing
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for parcel in &mut parcels {
        if *parcel > 20 {
            let half = *parcel / 2;
            *parcel -= half;
            parcels.push(half);
        }
    }
    parcels
}

// === reject: a loop that takes the list
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for parcel in parcels {
        if parcel > 20 {
            parcels.push(parcel / 2);
        }
    }
    parcels
}

// === reject: keeps the full weight
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] > 20 {
            parcels.push(parcels[i] / 2);
        }
    }
    parcels
}

// === reject: loses half of the weight
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] > 20 {
            parcels[i] -= parcels[i] / 2;
        }
    }
    parcels
}

// === reject: gives the larger half to the end
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] > 20 {
            let half = parcels[i] / 2;
            parcels.push(parcels[i] - half);
            parcels[i] = half;
        }
    }
    parcels
}

// === reject: loses one when the weight is odd
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] > 20 {
            let half = parcels[i] / 2;
            parcels[i] = half;
            parcels.push(half);
        }
    }
    parcels
}

// === reject: puts the new one right behind
pub fn split_heavy(parcels: Vec<i32>) -> Vec<i32> {
    let mut result = Vec::new();
    for parcel in parcels {
        if parcel > 20 {
            result.push(parcel - parcel / 2);
            result.push(parcel / 2);
        } else {
            result.push(parcel);
        }
    }
    result
}

// === reject: new parcels in the wrong order
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in (0..parcels.len()).rev() {
        if parcels[i] > 20 {
            let half = parcels[i] / 2;
            parcels[i] -= half;
            parcels.push(half);
        }
    }
    parcels
}

// === reject: new parcels in front
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut extra = Vec::new();
    for parcel in &mut parcels {
        if *parcel > 20 {
            let half = *parcel / 2;
            *parcel -= half;
            extra.push(half);
        }
    }
    for parcel in parcels {
        extra.push(parcel);
    }
    extra
}

// === reject: splits again and again
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut i = 0;
    while i < parcels.len() {
        while parcels[i] > 20 {
            let half = parcels[i] / 2;
            parcels[i] -= half;
            parcels.push(half);
        }
        i += 1;
    }
    parcels
}

// === reject: splits from 40 on
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] > 40 {
            let half = parcels[i] / 2;
            parcels[i] -= half;
            parcels.push(half);
        }
    }
    parcels
}

// === reject: splits only the first heavy one
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] > 20 {
            let half = parcels[i] / 2;
            parcels[i] -= half;
            parcels.push(half);
            break;
        }
    }
    parcels
}

// === reject: leaves out the last parcel
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 1..parcels.len() {
        if parcels[i - 1] > 20 {
            let half = parcels[i - 1] / 2;
            parcels[i - 1] -= half;
            parcels.push(half);
        }
    }
    parcels
}

// === reject: takes 20 off and leaves the rest
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] > 20 {
            let rest = parcels[i] - 20;
            parcels[i] = 20;
            parcels.push(rest);
        }
    }
    parcels
}
