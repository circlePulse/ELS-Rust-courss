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

// === accept: split_heavy: a second list
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let mut new = Vec::new(); for parcel in &mut parcels { if *parcel > 20 { let half = *parcel / 2; *parcel -= half; new.push(half); } } for n in new { parcels.push(n); } parcels }

// === accept: split_heavy: positions up to the old length
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let n = parcels.len(); for i in 0..n { if parcels[i] > 20 { let half = parcels[i] / 2; parcels[i] -= half; parcels.push(half); } } parcels }

// === accept: split_heavy: a range of len()
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let w = parcels[i]; if w > 20 { parcels[i] = w - w / 2; parcels.push(w / 2); } } parcels }

// === accept: split_heavy: a clone to read
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let old = parcels.clone(); for (i, w) in old.iter().enumerate() { if *w > 20 { parcels[i] -= w / 2; parcels.push(w / 2); } } parcels }

// === accept: split_heavy: extend
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let mut new = vec![]; for w in parcels.iter_mut() { if *w > 20 { new.push(*w / 2); *w -= *w / 2; } } parcels.extend(new); parcels }

// === accept: split_heavy: two new lists
pub fn split_heavy(parcels: Vec<i32>) -> Vec<i32> { let mut front = Vec::new(); let mut back = Vec::new(); for w in parcels { if w > 20 { front.push(w - w / 2); back.push(w / 2); } else { front.push(w); } } front.append(&mut back); front }

// === accept: split_heavy: while
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let end = parcels.len(); let mut i = 0; while i < end { if parcels[i] > 20 { let half = parcels[i] / 2; parcels.push(half); parcels[i] -= half; } i += 1; } parcels }

// === accept: split_heavy: iterators
pub fn split_heavy(parcels: Vec<i32>) -> Vec<i32> { parcels.iter().map(|w| if *w > 20 { w - w / 2 } else { *w }).chain(parcels.iter().filter(|w| **w > 20).map(|w| w / 2)).collect() }

// === reject: split_heavy: unchanged
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for parcel in &mut parcels { if *parcel > 20 { let half = *parcel / 2; *parcel -= half; parcels.push(half); } } parcels }

// === reject: split_heavy: splits the new ones too
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let mut i = 0; while i < parcels.len() { if parcels[i] > 20 { let half = parcels[i] / 2; parcels[i] -= half; parcels.push(half); } i += 1; } parcels }

// === reject: split_heavy: from 20 on
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let w = parcels[i]; if w >= 20 { parcels[i] = w - w / 2; parcels.push(w / 2); } } parcels }

// === reject: split_heavy: from 22 on
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let w = parcels[i]; if w > 21 { parcels[i] = w - w / 2; parcels.push(w / 2); } } parcels }

// === reject: split_heavy: the larger half at the end
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let w = parcels[i]; if w > 20 { parcels[i] = w / 2; parcels.push(w - w / 2); } } parcels }

// === reject: split_heavy: loses one for odd weights
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let w = parcels[i]; if w > 20 { parcels[i] = w / 2; parcels.push(w / 2); } } parcels }

// === reject: split_heavy: new ones beside the old
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let mut i = 0; while i < parcels.len() { let w = parcels[i]; if w > 20 { parcels[i] = w - w / 2; parcels.insert(i + 1, w / 2); i += 1; } i += 1; } parcels }

// === reject: split_heavy: new ones in front
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let mut new = vec![]; for w in &mut parcels { if *w > 20 { new.push(*w / 2); *w -= *w / 2; } } new.append(&mut parcels); new }

// === reject: split_heavy: new ones the other way round
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let mut new = vec![]; for w in &mut parcels { if *w > 20 { new.push(*w / 2); *w -= *w / 2; } } while let Some(n) = new.pop() { parcels.push(n); } parcels }

// === reject: split_heavy: new ones sorted
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let mut new = vec![]; for w in &mut parcels { if *w > 20 { new.push(*w / 2); *w -= *w / 2; } } new.sort(); parcels.extend(new); parcels }

// === reject: split_heavy: does not make the old one lighter
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let w = parcels[i]; if w > 20 { parcels.push(w / 2); } } parcels }

// === reject: split_heavy: only the first heavy one
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let w = parcels[i]; if w > 20 { parcels[i] = w - w / 2; parcels.push(w / 2); break; } } parcels }

// === reject: split_heavy: 20 stays
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let w = parcels[i]; if w > 20 { parcels[i] = 20; parcels.push(w - 20); } } parcels }

// === reject: split_heavy: not the last one
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let n = parcels.len(); for i in 1..n { let w = parcels[i - 1]; if w > 20 { parcels[i - 1] = w - w / 2; parcels.push(w / 2); } } parcels }

// === reject: split_heavy: not the first one
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 1..parcels.len() { let w = parcels[i]; if w > 20 { parcels[i] = w - w / 2; parcels.push(w / 2); } } parcels }

// === reject: split_heavy: only what still weighs too much once more
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for _ in 0..2 { for i in 0..parcels.len() { let w = parcels[i]; if w > 20 { parcels[i] = w - w / 2; parcels.push(w / 2); } } } parcels }

// === reject: split_heavy: at most 255 at the end
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let n = parcels.len(); for i in 0..n { let w = parcels[i]; if w > 20 { parcels[i] = w - w / 2; if parcels.len() < n + 255 { parcels.push(w / 2); } } } parcels }

// === reject: split_heavy: drops empty parcels
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let w = parcels[i]; if w > 20 { parcels[i] = w - w / 2; parcels.push(w / 2); } } parcels.retain(|w| *w > 0); parcels }

// === reject: split_heavy: half through a u8
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let w = parcels[i]; if w > 20 { let h = (w / 2) as u8 as i32; parcels[i] = w - h; parcels.push(h); } } parcels }

// === accept: split_heavy: counts first
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let mut heavy = vec![]; for i in 0..parcels.len() { if parcels[i] > 20 { heavy.push(i); } } for i in heavy { let half = parcels[i] / 2; parcels[i] = parcels[i] - half; parcels.push(half); } parcels }

// === accept: split_heavy: split_off
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let mut all = parcels.split_off(0); let mut new = Vec::new(); for w in &mut all { if *w > 20 { let h = *w / 2; *w -= h; new.push(h); } } all.extend_from_slice(&new); all }

// === accept: split_heavy: take(n) of positions with half rounded by shift
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { if parcels[i] > 20 { let h = parcels[i] >> 1; parcels[i] -= h; parcels.push(h); } } parcels }

// === reject: split_heavy: an end that is one too early
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let n = parcels.len(); if n == 0 { return parcels; } for i in 0..n - 1 { if parcels[i] > 20 { let h = parcels[i] / 2; parcels[i] -= h; parcels.push(h); } } parcels }

// === reject: split_heavy: a new parcel for each, 0 for light ones
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { for i in 0..parcels.len() { let h = if parcels[i] > 20 { parcels[i] / 2 } else { 0 }; parcels[i] -= h; parcels.push(h); } parcels }

// === reject: split_heavy: positions shift after an insert
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> { let n = parcels.len(); for i in 0..n { if parcels[i] > 20 { let h = parcels[i] / 2; parcels[i] -= h; parcels.insert(n, h); } } parcels }

// === accept: new list, whole answer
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
