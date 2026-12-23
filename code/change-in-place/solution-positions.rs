pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for i in 0..depths.len() {
        if depths[i] > highest {
            depths[i] = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    let mut mine = depths;
    for i in 0..mine.len() {
        mine[i] *= 2;
    }
    raise_all(&mut mine, 3);
    limit_all(&mut mine, 100);
    mine
}
