// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: keeps the second number instead
pub fn swap(a: &mut i32, b: &mut i32) {
    let kept = *b;
    *b = *a;
    *a = kept;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: keeps both numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let first = *a;
    let second = *b;
    *a = second;
    *b = first;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: swaps with a tuple
pub fn swap(a: &mut i32, b: &mut i32) {
    let (x, y) = (*b, *a);
    *a = x;
    *b = y;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: assigns both at once
pub fn swap(a: &mut i32, b: &mut i32) {
    (*a, *b) = (*b, *a);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: swaps with replace
pub fn swap(a: &mut i32, b: &mut i32) {
    *b = std::mem::replace(a, *b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: swaps the bits with exclusive or
pub fn swap(a: &mut i32, b: &mut i32) {
    *a ^= *b;
    *b ^= *a;
    *a ^= *b;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: swaps by adding and wrapping around
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = a.wrapping_add(*b);
    *b = a.wrapping_sub(*b);
    *a = a.wrapping_sub(*b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: borrows again in every loop
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in &mut *depths {
        *depth = *depth + by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        if *depth >= highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: counts positions with while
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut i = 0;
    while i < depths.len() {
        depths[i] = depths[i] + by;
        i += 1;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let mut i = 0;
    while i < depths.len() {
        if depths[i] > highest {
            depths[i] = highest;
        }
        i += 1;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: builds a new list and puts it in place of the old one
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut raised = Vec::new();
    for depth in &*depths {
        raised.push(*depth + by);
    }
    *depths = raised;
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let mut limited = Vec::new();
    for i in 0..depths.len() {
        if depths[i] > highest {
            limited.push(highest);
        } else {
            limited.push(depths[i]);
        }
    }
    *depths = limited;
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: changes a clone and hands it over
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut copy = depths.clone();
    for i in 0..copy.len() {
        copy[i] += by;
    }
    *depths = copy;
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: empties the list and fills it again
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let old = std::mem::take(depths);
    for depth in old {
        depths.push(depth + by);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: with for_each and min
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    depths.iter_mut().for_each(|d| *d += by);
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.iter_mut().for_each(|d| *d = (*d).min(highest));
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: lends each number to a helper
fn add(number: &mut i32, by: i32) {
    *number += by;
}

fn cap(number: &mut i32, highest: i32) {
    if *number > highest {
        *number = highest;
    }
}

pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        add(depth, by);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for i in 0..depths.len() {
        cap(&mut depths[i], highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: goes down by one until it fits
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        while *depth > highest {
            *depth -= 1;
        }
    }
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: calculates in a larger type
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        let sum = *depth as i64 + by as i64;
        *depth = sum as i32;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === reject: changes nothing in the start
pub fn swap(a: &mut i32, b: &mut i32) {
    todo!()
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    todo!()
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    todo!()
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swaps the names of the references
pub fn swap(a: &mut i32, b: &mut i32) {
    let (a, b) = (b, a);
    println!("{a} {b}");
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: sets only the first number
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = *b;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: keeps the wrong number
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *b;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swaps only if the first is smaller
pub fn swap(a: &mut i32, b: &mut i32) {
    if *a < *b {
        let old = *a;
        *a = *b;
        *b = old;
    }
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swaps by adding, which overflows
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = *a + *b;
    *b = *a - *b;
    *a = *a - *b;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swaps through f32
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a as f32;
    *a = *b;
    *b = old as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swaps through a small number type
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a as i16;
    *a = *b;
    *b = old as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: forgets the star in swap
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = a;
    a = b;
    b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: sets the amount instead of adding it
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth = by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: subtracts
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth -= by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: adds only a positive amount
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        if by > 0 {
            *depth += by;
        }
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: adds the size of the amount
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by.abs();
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: leaves out the first number
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 1..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: leaves out the last number
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut i = 0;
    while i + 1 < depths.len() {
        depths[i] += by;
        i += 1;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: goes one position too far
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..=depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: gives up after 255 numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for (i, depth) in depths.iter_mut().enumerate() {
        if i < 255 {
            *depth += by;
        }
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: adds the raised numbers at the end
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        let raised = depths[i] + by;
        depths.push(raised);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: changes copies of the numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        let mut depth = depths[i];
        depth += by;
        println!("{depth}");
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: puts the raised list in a new variable
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let depths: Vec<i32> = depths.iter().map(|d| d + by).collect();
    println!("{depths:?}");
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pushes while going through the list
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in &*depths {
        depths.push(*depth + by);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: adds to the reference
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        depth = depth + by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: makes every number the highest
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: takes the larger of the two
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.max(*depth);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: removes what is too high
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.retain(|d| *d <= highest);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: stops one below the limit
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth >= highest {
            *depth = highest - 1;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: sorts the list as well
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.sort();
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: treats a limit below 0 as 0
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let highest = highest.max(0);
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: turns what is too high into 0
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = 0;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: compares a reference with a number
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: mem::swap, iter_mut with for_each, and min
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    depths.iter_mut().for_each(|depth| *depth += by);
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.iter_mut().for_each(|depth| *depth = highest.min(*depth));
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: while loops with an index, and >= in the comparison
pub fn swap(a: &mut i32, b: &mut i32) {
    let old_a = *a;
    let old_b = *b;
    *b = old_a;
    *a = old_b;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut i = 0;
    while i < depths.len() {
        depths[i] = depths[i] + by;
        i += 1;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let mut i = depths.len();
    while i > 0 {
        i -= 1;
        // for an equal number this changes nothing
        if depths[i] >= highest {
            depths[i] = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: puts a whole new list in the place of the old one
pub fn swap(a: &mut i32, b: &mut i32) {
    (*a, *b) = (*b, *a);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    *depths = depths.iter().map(|depth| depth + by).collect();
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let mut new = Vec::new();
    for depth in depths.iter() {
        if *depth > highest {
            new.push(highest);
        } else {
            new.push(*depth);
        }
    }
    *depths = new;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: swap with exclusive or, limit with a calculation instead of if
pub fn swap(a: &mut i32, b: &mut i32) {
    *a ^= *b;
    *b ^= *a;
    *a ^= *b;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths.iter_mut().rev() {
        *depth -= -by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = (*depth + highest - (*depth - highest).abs()) / 2;
    }
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: swap with plus and minus that wrap around on purpose
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = a.wrapping_add(*b);
    *b = a.wrapping_sub(*b);
    *a = a.wrapping_sub(*b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth = depth.saturating_add(by);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth -= (*depth - highest).max(0);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: swap adds in i64, the lists are counted up and down in steps of one
pub fn swap(a: &mut i32, b: &mut i32) {
    let sum = *a as i64 + *b as i64;
    *a = (sum - *a as i64) as i32;
    *b = (sum - *b as i64) as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        let goal = *depth + by;
        while *depth < goal {
            *depth += 1;
        }
        while *depth > goal {
            *depth -= 1;
        }
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        while *depth > highest {
            *depth -= 1;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: mem::replace and mem::take
use std::mem;

pub fn swap(a: &mut i32, b: &mut i32) {
    *a = mem::replace(b, *a);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let old = mem::take(depths);
    for depth in old {
        depths.push(depth + by);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let old = mem::take(depths);
    *depths = old
        .into_iter()
        .map(|depth| if depth > highest { highest } else { depth })
        .collect::<Vec<i32>>();
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: recursion with split_first_mut and halves
pub fn swap(a: &mut i32, b: &mut i32) {
    // one bit after the other
    fn bits(a: &mut i32, b: &mut i32, place: u32) {
        if place == 32 {
            return;
        }
        let bit = 1 << place;
        if *a & bit != *b & bit {
            *a ^= bit;
            *b ^= bit;
        }
        bits(a, b, place + 1);
    }
    bits(a, b, 0);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    fn go(rest: &mut [i32], by: i32) {
        if let Some((first, others)) = rest.split_first_mut() {
            *first += by;
            go(others, by);
        }
    }
    go(depths, by);
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    fn go(part: &mut [i32], highest: i32) {
        match part {
            [] => {}
            [one] => {
                if *one > highest {
                    *one = highest;
                }
            }
            _ => {
                let (left, right) = part.split_at_mut(part.len() / 2);
                go(left, highest);
                go(right, highest);
            }
        }
    }
    go(&mut depths[..], highest);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: takes numbers off at the front and puts them back at the end
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut pair = vec![*a, *b];
    *a = pair.pop().unwrap();
    *b = pair.pop().unwrap();
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for _ in 0..depths.len() {
        let depth = depths.remove(0);
        depths.push(depth + by);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let mut other = Vec::new();
    while let Some(depth) = depths.pop() {
        other.push(depth.min(highest));
    }
    while let Some(depth) = other.pop() {
        depths.push(depth);
    }
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: looks for the next number that is too high until there is none
pub fn swap(a: &mut i32, b: &mut i32) {
    if *a != *b {
        let temp = a.clone();
        a.clone_from(b);
        b.clone_from(&temp);
    }
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    if by == 0 {
        return;
    }
    let mut iter = depths.iter_mut();
    loop {
        match iter.next() {
            Some(depth) => *depth += by,
            None => return,
        }
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    while let Some(i) = depths.iter().position(|depth| *depth > highest) {
        depths[i] = highest;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: calculates in i16, which is large enough for the lists
pub fn swap(a: &mut i32, b: &mut i32) {
    let [x, y] = [*a, *b];
    *a = y;
    *b = x;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let by = by as i16;
    for depth in depths {
        let sum = *depth as i16 + by;
        *depth = sum as i32;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let highest: i16 = highest.try_into().unwrap();
    for depth in depths {
        let small = i16::try_from(*depth).unwrap();
        *depth = i32::from(small.min(highest));
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: goes through f64, which holds every i32 exactly
pub fn swap(a: &mut i32, b: &mut i32) {
    let x = *a as f64;
    let y = *b as f64;
    *a = y as i32;
    *b = x as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth = (*depth as f64 + by as f64) as i32;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = f64::min(*depth as f64, highest as f64) as i32;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: clamp with the lowest number that the text allows
pub fn swap(a: &mut i32, b: &mut i32) {
    let keep: i32;
    keep = *b;
    *b = *a;
    *a = keep;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for n in depths.iter_mut() {
        let new = by + *n;
        *n = new;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).clamp(-1000, highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: checks the limits from the text with assert
pub fn swap(a: &mut i32, b: &mut i32) {
    let (x, y) = (*a, *b);
    *a = y;
    *b = x;
    assert!(*a == y && *b == x);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    assert!(depths.len() <= 1000);
    assert!((-1000..=1000).contains(&by), "by is not allowed");
    for depth in depths {
        assert!(*depth >= -1000 && *depth <= 1000);
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    if highest < -1000 || highest > 1000 || depths.len() > 1000 {
        panic!("not allowed");
    }
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: a function that takes a closure does the work for both lists
fn change_each(depths: &mut Vec<i32>, change: impl Fn(i32) -> i32) {
    for depth in depths {
        *depth = change(*depth);
    }
}

pub fn swap(a: &mut i32, b: &mut i32) {
    let mut both = (*a, *b);
    both = (both.1, both.0);
    *a = both.0;
    *b = both.1;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    change_each(depths, |depth| depth + by)
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    change_each(depths, |depth| match depth.cmp(&highest) {
        std::cmp::Ordering::Greater => highest,
        _ => depth,
    })
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: a trait of its own and a struct that holds the borrowed list
trait Depth {
    fn raise(&mut self, by: i32);
    fn limit(&mut self, highest: i32);
}

impl Depth for i32 {
    fn raise(&mut self, by: i32) {
        *self += by;
    }

    fn limit(&mut self, highest: i32) {
        if highest < *self {
            *self = highest;
        }
    }
}

struct River<'a> {
    depths: &'a mut Vec<i32>,
}

impl River<'_> {
    fn each<F: FnMut(&mut i32)>(&mut self, mut f: F) {
        for depth in self.depths.iter_mut() {
            f(depth);
        }
    }
}

struct Pair {
    left: i32,
    right: i32,
}

pub fn swap(a: &mut i32, b: &mut i32) {
    let Pair { left, right } = Pair { left: *b, right: *a };
    *a = left;
    *b = right;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    River { depths }.each(|depth| depth.raise(by));
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let mut river = River { depths };
    river.each(|depth| depth.limit(highest));
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: Cell::from_mut and shared access
use std::cell::Cell;

pub fn swap(a: &mut i32, b: &mut i32) {
    Cell::from_mut(a).swap(Cell::from_mut(b));
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let cells = Cell::from_mut(depths.as_mut_slice()).as_slice_of_cells();
    for cell in cells {
        cell.set(cell.get() + by);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let cells = Cell::from_mut(&mut depths[..]).as_slice_of_cells();
    for cell in cells {
        if cell.get() > highest {
            cell.replace(highest);
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: unsafe with raw pointers, but correct
pub fn swap(a: &mut i32, b: &mut i32) {
    // a and b can never lead to the same number
    unsafe { std::ptr::swap(a, b) }
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let count = depths.len();
    let start = depths.as_mut_ptr();
    for i in 0..count {
        unsafe {
            *start.add(i) += by;
        }
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for i in 0..depths.len() {
        let depth = unsafe { depths.get_unchecked_mut(i) };
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: retain_mut that keeps everything, and splice
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut pair = [*a, *b];
    pair.reverse();
    [*a, *b] = pair;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    depths.retain_mut(|depth| {
        *depth += by;
        true
    });
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let limited: Vec<i32> = depths.iter().map(|&d| std::cmp::min(d, highest)).collect();
    depths.splice(.., limited);
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: chunks of the list on several threads
use std::thread;

pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    thread::scope(|s| {
        s.spawn(|| *a = *b);
    });
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    thread::scope(|s| {
        for chunk in depths.chunks_mut(256) {
            s.spawn(move || {
                for depth in chunk {
                    *depth += by;
                }
            });
        }
    });
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let middle = depths.len() / 2;
    let (left, right) = depths.split_at_mut(middle);
    let limit = |part: &mut [i32]| {
        for depth in part {
            if *depth > highest {
                *depth = highest;
            }
        }
    };
    thread::scope(|s| {
        s.spawn(|| limit(left));
        limit(right);
    });
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: writes the numbers as text and reads them back
pub fn swap(a: &mut i32, b: &mut i32) {
    let text = format!("{b} {a}");
    let (left, right) = text.split_once(' ').unwrap();
    *a = left.parse().unwrap();
    *b = right.parse().unwrap();
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut line = String::new();
    for depth in depths.iter() {
        line.push_str(&format!("{};", depth + by));
    }
    depths.clear();
    for part in line.split_terminator(';') {
        depths.push(part.parse::<i32>().unwrap());
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let old = depths.clone();
    depths.clear();
    depths.extend(old.iter().map(|&d| if d > highest { highest } else { d }));
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: prints what it does along the way
pub fn swap(a: &mut i32, b: &mut i32) {
    println!("before: a = {a}, b = {b}");
    let old = *a;
    *a = *b;
    *b = old;
    println!("after: a = {a}, b = {b}");
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for (i, depth) in depths.iter_mut().enumerate() {
        *depth += by;
        eprintln!("{i}: {depth}");
    }
    dbg!(depths.len());
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        if *depth > highest {
            println!("{depth} becomes {highest}");
            *depth = highest;
        }
    }
    println!("{depths:?}");
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: odd formatting, attributes, return at the end, tests in the file
#![allow(clippy::all, unused_parens, unused_unsafe)]
//! Lesson: change what you were lent.

/// Exchanges two numbers.
#[inline(always)]
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a; *a = *b; *b = old; return;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in &mut *depths { { *depth = ((*depth) + (by)) } }; return ()
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    'all: for depth in depths
        /* every single one */
    {
        if !(*depth > highest) { continue 'all }
        * depth = highest ;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works() {
        let (mut a, mut b) = (3, 8);
        swap(&mut a, &mut b);
        assert_eq!((a, b), (8, 3));
        let mut list = vec![4, 12, 9, 30];
        limit_all(&mut list, 10);
        assert_eq!(list, [4, 10, 9, 10]);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: raises by calling itself, limits by way of a sorted list of places
pub fn swap(a: &mut i32, b: &mut i32) {
    let bytes = a.to_le_bytes();
    *a = i32::from_le_bytes(b.to_le_bytes());
    *b = i32::from_le_bytes(bytes);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    // half of it first, then the rest
    if by.abs() > 1 {
        raise_all(depths, by / 2);
        raise_all(depths, by - by / 2);
    } else {
        for depth in depths {
            *depth += by;
        }
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let mut places: Vec<usize> = (0..depths.len()).collect();
    places.sort_by_key(|&i| std::cmp::Reverse(depths[i]));
    for i in places {
        if depths[i] <= highest {
            break; // everything after this is lower still
        }
        depths[i] = highest;
    }
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: limit_all is made of raise_all: shifts the list, cuts at 0, shifts back
pub fn swap(a: &mut i32, b: &mut i32) {
    let (left, right) = (&mut *a, &mut *b);
    let old = *right;
    *right = *left;
    *left = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let Some(last) = depths.pop() else { return };
    raise_all(depths, by);
    depths.push(last + by);
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    // now the limit is 0, and only positive numbers are too high
    raise_all(depths, -highest);
    for depth in depths.iter_mut() {
        if depth.is_positive() {
            *depth = 0;
        }
    }
    raise_all(depths, highest);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: mem::swap by its path, iter_mut and min
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b)
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    depths.iter_mut().for_each(|depth| *depth += by)
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.iter_mut().for_each(|depth| *depth = highest.min(*depth))
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: exchange with xor, which works for every i32
pub fn swap(a: &mut i32, b: &mut i32) {
    *a ^= *b;
    *b ^= *a;
    *a ^= *b;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut i = 0;
    while i < depths.len() {
        depths[i] = depths[i] + by;
        i += 1;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for i in (0..depths.len()).rev() {
        if highest < depths[i] {
            depths[i] = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: sum and difference with wrapping arithmetic
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = a.wrapping_add(*b);
    *b = a.wrapping_sub(*b);
    *a = a.wrapping_sub(*b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths.iter_mut() {
        *depth -= -by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        let too_much = *depth - highest;
        *depth -= too_much.max(0);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: exchange through a sum in an f64, which holds every sum of two i32
pub fn swap(a: &mut i32, b: &mut i32) {
    let sum = *a as f64 + *b as f64;
    *a = (sum - *a as f64) as i32;
    *b = (sum - *b as f64) as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth = (*depth as f32 + by as f32) as i32;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = (*depth as f32).min(highest as f32) as i32;
    }
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: tuple on both sides and a completely new list put in place
pub fn swap(a: &mut i32, b: &mut i32) {
    (*a, *b) = (*b, *a);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    *depths = depths.iter().map(|depth| depth + by).collect();
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let old = std::mem::take(depths);
    for depth in old {
        depths.push(if depth > highest { highest } else { depth });
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: no_std with alloc and core::mem::replace
#![no_std]
extern crate alloc;
use alloc::vec::Vec;

pub fn swap(a: &mut i32, b: &mut i32) {
    *b = core::mem::replace(a, *b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = core::cmp::min(*depth, highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: retain_mut that keeps everything and changes it on the way
use std::mem;

pub fn swap(a: &mut i32, b: &mut i32) {
    mem::swap(&mut *b, &mut *a);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    depths.retain_mut(|depth| {
        *depth += by;
        true
    });
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.retain_mut(|depth| {
        *depth = (*depth).min(highest);
        true
    });
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: one step at a time, up or down
pub fn swap(a: &mut i32, b: &mut i32) {
    let (x, y) = (*a, *b);
    {
        *a = y;
    }
    {
        *b = x;
    }
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for _ in 0..by.abs() {
        for depth in &mut *depths {
            if by > 0 {
                *depth += 1;
            } else {
                *depth -= 1;
            }
        }
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        while *depth > highest {
            *depth -= 1;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: Cell in place of the mutable references
use std::cell::Cell;

pub fn swap(a: &mut i32, b: &mut i32) {
    Cell::from_mut(a).swap(Cell::from_mut(b));
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let cells = Cell::from_mut(depths.as_mut_slice()).as_slice_of_cells();
    for cell in cells {
        cell.set(cell.get() + by);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for cell in Cell::from_mut(&mut depths[..]).as_slice_of_cells() {
        if cell.get() > highest {
            cell.replace(highest);
        }
    }
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: raw pointers and unsafe
pub fn swap(a: &mut i32, b: &mut i32) {
    unsafe { std::ptr::swap(a, b) };
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let start = depths.as_mut_ptr();
    for i in 0..depths.len() {
        unsafe {
            *start.add(i) += by;
        }
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let len = depths.len();
    let mut p = depths.as_mut_ptr();
    let end = unsafe { p.add(len) };
    while p < end {
        unsafe {
            if p.read() > highest {
                p.write(highest);
            }
            p = p.add(1);
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: recursion over split_first_mut and mutable slice patterns
pub fn swap(a: &mut i32, b: &mut i32) {
    let both = [*a, *b];
    [*b, *a] = both;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    fn go(rest: &mut [i32], by: i32) {
        if let Some((one, more)) = rest.split_first_mut() {
            *one += by;
            go(more, by);
        }
    }
    go(depths, by)
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    fn go(rest: &mut [i32], highest: i32) {
        match rest {
            [] => {}
            [one] => *one = highest.min(*one),
            _ => {
                let (left, right) = rest.split_at_mut(rest.len() / 2);
                go(left, highest);
                go(right, highest);
            }
        }
    }
    go(depths, highest)
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: changes a sorted list of places and leaves the order alone
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut both = vec![*a, *b];
    both.swap(0, 1);
    *b = both.pop().unwrap();
    *a = both.pop().unwrap();
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let copy = depths.clone();
    for (i, depth) in copy.iter().enumerate() {
        depths[i] = depth + by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let mut places: Vec<usize> = (0..depths.len()).collect();
    places.sort_by_key(|&i| std::cmp::Reverse(depths[i]));
    for i in places {
        if depths[i] <= highest {
            break;
        }
        depths[i] = highest;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: the numbers travel as text
pub fn swap(a: &mut i32, b: &mut i32) {
    let text = format!("{a} {b}");
    let (x, y) = text.split_once(' ').unwrap();
    *a = y.parse().unwrap();
    *b = x.parse().unwrap();
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        let new: i32 = depth.to_string().parse::<i32>().unwrap() + by;
        *depth = new;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let old: Vec<i32> = depths.drain(..).collect();
    depths.extend(old.into_iter().map(|depth| depth.min(highest)));
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: raise_all calls the own swap, and numbers in an i16
pub fn swap(a: &mut i32, b: &mut i32) {
    let a_bytes = a.to_ne_bytes();
    a.clone_from(b);
    b.clone_from(&i32::from_ne_bytes(a_bytes));
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        // The largest sum is 2000, so an i16 is enough.
        let mut new = i32::from(*depth as i16 + by as i16);
        swap(depth, &mut new);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        let mut top = highest;
        if *depth > top {
            swap(&mut top, depth);
        }
    }
}

pub fn pour(a: &mut i32, b: &mut i32) {
    let sum = *a + *b;
    *a = 0;
    *b = sum;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: leaves early when there is nothing to do, and ends with return
pub fn swap(a: &mut i32, b: &mut i32) {
    if *a == *b {
        return;
    }
    let old: i32 = *a; *a = *b; *b = old;
    return;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    if by == 0 || depths.is_empty() {
        return;
    }
    for depth in depths { *depth += by }
    return ();
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let Some(&top) = depths.iter().max() else { return };
    if top <= highest { return; }
    for depth in depths { if *depth >= highest { *depth = highest } }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: a match and a multiplication with a truth value, with odd formatting
pub fn swap(a: &mut i32, b: &mut i32) { let c
    = *a;*a=*
b;*b
=c }

/// Not `todo!()` any more.
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for &mut ref mut depth in depths { *depth=match by{0=>*depth,by=>by+*depth}; println!("error[E0502]: {depth}"); }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths { *depth -= (*depth - highest) * (*depth > highest) as i32; }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: builds the new half behind the old one and drains the old one
pub fn swap(a: &mut i32, b: &mut i32) {
    let packed = (*a as u32 as u64) << 32 | *b as u32 as u64;
    let turned = packed.rotate_left(32);
    *a = (turned >> 32) as i32;
    *b = turned as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let n = depths.len();
    for i in 0..n {
        depths.push(depths[i] + by);
    }
    depths.drain(..n);
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for _ in 0..depths.len() {
        let depth = depths.remove(0);
        depths.push(std::cmp::min(depth, highest));
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *to + *from;
    *from -= *from;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: pour, with replace
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::replace(from, 0);
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: pour, drop by drop
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    while *from > 0 {
        *from -= 1;
        *to += 1;
    }
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: pour, both at once
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    (*from, *to) = (0, *from + *to);
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: pour, with swap
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *from += *to;
    *to = 0;
    swap(from, to);
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: pour, with a condition for nothing
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    if *from == 0 {
        return;
    }
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: corrected, iter_mut
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in depths.iter_mut() {
        *depth = *depth * 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    return depths;
}

// === accept: corrected, everything in one loop
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth = *depth * 2 + 3;
        if *depth > 100 {
            *depth = 100;
        }
    }
    depths
}

// === accept: corrected, limited before in another way
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    limit_all(&mut depths, 49);
    for depth in &mut depths {
        *depth += *depth;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: corrected, one reference for everything
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    let list = &mut depths;
    for depth in &mut *list {
        *depth *= 2;
    }
    raise_all(list, 3);
    limit_all(list, 100);
    depths
}

// === accept: corrected, a clone is given back
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    let mut copy = depths.clone();
    for depth in &mut copy {
        *depth *= 2;
    }
    raise_all(&mut copy, 3);
    limit_all(&mut copy, 100);
    copy
}

// === accept: corrected, a helper of its own
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    fn double(depth: &mut i32) {
        *depth *= 2;
    }
    for depth in &mut depths {
        double(depth);
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: by a tester: pour, adds, then empties
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }

// === accept: by a tester: pour, without +=
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(from: &mut i32, to: &mut i32) { *to = *to + *from; *from = 0; }

// === accept: by a tester: pour, through a variable
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(from: &mut i32, to: &mut i32) { let water = *from; *from = 0; *to += water; }

// === accept: by a tester: pour, one by one
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(from: &mut i32, to: &mut i32) { while *from > 0 { *from -= 1; *to += 1; } }

// === accept: by a tester: pour, subtracts itself
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(from: &mut i32, to: &mut i32) { *to += *from; *from -= *from; }

// === accept: by a tester: pour, mem::take
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(from: &mut i32, to: &mut i32) { *to += std::mem::take(from); }

// === accept: by a tester: pour, with swap
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(from: &mut i32, to: &mut i32) { let sum = *from + *to; *from = sum; *to = 0; swap(from, to); }

// === accept: by a tester: pour, replace, and an empty return type
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(first: &mut i32, second: &mut i32) -> () { let old = std::mem::replace(first, 0); *second = old + *second; }

// === accept: by a tester: pour, a tuple
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { (*a, *b) = (0, *a + *b); }

// === accept: by a tester: pour, += with a reference
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { *b += &*a; *a *= 0; }

// === accept: by a tester: pour, recursion
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { if *a == 0 { return; } *a -= 1; *b += 1; pour(a, b) }

// === accept: by a tester: corrected, a mut parameter
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for depth in &mut depths { *depth *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }

// === accept: by a tester: corrected, moved into a mut variable
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { let mut list = depths; for i in 0..list.len() { list[i] = list[i] * 2; } raise_all(&mut list, 3); limit_all(&mut list, 100); return list; }

// === accept: by a tester: corrected, iter_mut
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for n in v.iter_mut() { *n += *n; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === accept: by a tester: corrected, a new list
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { let mut out = Vec::new(); for d in depths { out.push(d * 2); } raise_all(&mut out, 3); limit_all(&mut out, 100); out }

// === accept: by a tester: corrected, map
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { depths.into_iter().map(|d| (d * 2 + 3).min(100)).collect() }

// === accept: by a tester: corrected, everything in one loop
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d = *d * 2 + 3; if *d > 100 { *d = 100; } } depths }

// === accept: by a tester: corrected, a reference in a variable, lent on
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { let list = &mut depths; for i in 0..list.len() { list[i] *= 2; } raise_all(list, 3); limit_all(list, 100); depths }

// === accept: by a tester: corrected, shadowed as mut
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { let mut depths = depths; for d in &mut depths { *d <<= 1; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }

// === accept: by a tester: corrected, limited first, by thinking
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { limit_all(&mut depths, 49); for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); for (i, d) in depths.clone().into_iter().enumerate() { if d == 101 { depths[i] = 100; } } depths }

// === accept: by a tester: corrected, with helper functions of its own
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
fn double_all(list: &mut Vec<i32>) { for n in list { *n *= 2; } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { double_all(&mut depths); raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }

// === accept: by a tester: corrected, raise_all in between, one by one
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { let mut all = Vec::new(); for d in depths { let mut one = vec![d * 2]; raise_all(&mut one, 3); limit_all(&mut one, 100); all.push(one[0]); } all }

// === reject: swap overwrites the first number before it is saved
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = *b;
    *b = *a;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap exchanges only its own two references
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = a;
    let a = b;
    let b = old;
    println!("a is {a}, b is {b}");
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap exchanges copies of the numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut x = *a;
    let mut y = *b;
    std::mem::swap(&mut x, &mut y);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap adds with saturating_add, so a large sum is cut off
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = a.saturating_add(*b);
    *b = *a - *b;
    *a = *a - *b;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap always puts the higher number into a
pub fn swap(a: &mut i32, b: &mut i32) {
    let high = (*a).max(*b);
    let low = (*a).min(*b);
    *a = high;
    *b = low;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap goes through f32, which rounds large numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a as f32;
    *a = *b;
    *b = old as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap multiplies and divides, which fails for zero
pub fn swap(a: &mut i32, b: &mut i32) {
    let product = *a as i64 * *b as i64;
    *a = (product / *a as i64) as i32;
    *b = (product / *b as i64) as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap remembers the old number of the very first call
use std::sync::OnceLock;

static OLD: OnceLock<i32> = OnceLock::new();

pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *OLD.get_or_init(|| *a);
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap writes the two numbers from the example
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = 8;
    *b = 3;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all does nothing for a negative by
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        for _ in 0..by {
            *depth += 1;
        }
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all always goes up, even if by is negative
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by.abs();
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all changes a copy of the list
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut copy = depths.clone();
    for depth in &mut copy {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all puts the new numbers behind the old ones
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        let new = depths[i] + by;
        depths.push(new);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all goes from 0 to len() - 1 inclusive and fails for an empty list
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let last = depths.len() - 1;
    for i in 0..=last {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all stops at 0, as if a depth could not be negative
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth = (*depth + by).max(0);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all looks up the place by value and hits the first of two equal numbers twice
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let old = depths.clone();
    for number in &old {
        let place = old.iter().position(|n| n == number).unwrap();
        depths[place] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all skips the number 0
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        if *depth != 0 {
            *depth += by;
        }
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all adds up what it was given in earlier calls
use std::cell::Cell;

thread_local! {
    static RAISE: Cell<i32> = const { Cell::new(0) };
}

pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    RAISE.set(RAISE.get() + by);
    for depth in depths {
        *depth += RAISE.get();
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all makes by an i8 first
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let step = by as i8;
    for depth in depths {
        *depth += step as i32;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all removes the numbers that are too high
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.retain(|depth| *depth <= highest);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all lifts the low numbers instead
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = (*depth).max(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all compares the size without the sign
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if depth.abs() > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all compares as u32, so negative numbers look very high
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth as u32 > highest as u32 {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all lets a number pass that is 1 too high
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest + 1 {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all changes only the first number that is too high
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    if let Some(depth) = depths.iter_mut().find(|depth| **depth > highest) {
        *depth = highest;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all sorts the list, so the order changes
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.sort();
    for i in (0..depths.len()).rev() {
        if depths[i] <= highest {
            break;
        }
        depths[i] = highest;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all counts down 1000 times at most, but the distance can be 2000
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        for _ in 0..1000 {
            if *depth > highest {
                *depth -= 1;
            }
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all thinks that a limit of 0 means no limit
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    if highest == 0 {
        return;
    }
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all looks at the first 256 numbers only
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut().take(256) {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all does not let a number be lower than 0
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        } else if *depth < 0 {
            *depth = 0;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: does not compile, the star is missing in raise_all
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: does not compile, limit_all goes through the list with & only
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter() {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: does not compile, swap keeps the reference instead of the number
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = a;
    *a = *b;
    *b = *old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: does not compile, raise_all uses the list again after the loop has taken it
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
    println!("changed {} numbers", depths.len());
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths.iter_mut() {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap exchanges its own two references and not the numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut a = a;
    let mut b = b;
    std::mem::swap(&mut a, &mut b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap with a sum that stops at the largest i32
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = a.saturating_add(*b);
    *b = a.wrapping_sub(*b);
    *a = a.wrapping_sub(*b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap packs both numbers and forgets the sign of the second
pub fn swap(a: &mut i32, b: &mut i32) {
    let packed = ((*a as i64) << 32) | *b as i64;
    *a = packed as i32;
    *b = (packed >> 32) as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all changes a copy
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut depths = depths.clone();
    for depth in &mut depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all stops after 255 numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut i: u8 = 0;
    while (i as usize) < depths.len() && i < u8::MAX {
        depths[i as usize] += by;
        i += 1;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all takes by as an i8
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += i32::from(by as i8);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all finds each number by its value and hits an equal one before it
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let old = depths.clone();
    for number in &old {
        let place = old.iter().position(|other| other == number).unwrap();
        depths[place] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all adds the sum of all calls so far
use std::sync::atomic::{AtomicI32, Ordering};

static BY: AtomicI32 = AtomicI32::new(0);

pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    BY.fetch_add(by, Ordering::SeqCst);
    for depth in depths {
        *depth += BY.load(Ordering::SeqCst);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all does not touch the last number and crashes for an empty list
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let last = depths.len() - 1;
    for depth in &mut depths[..last] {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all takes the higher numbers out
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.retain(|depth| *depth <= highest);
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all lifts negative numbers to zero
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        } else if *depth < 0 {
            *depth = 0;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all does nothing for a limit of 0 or less
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    if highest <= 0 {
        return;
    }
    for depth in depths {
        *depth = (*depth).min(highest);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all sorts to find the high numbers and leaves the list sorted
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.sort();
    let mut i = depths.len();
    while i > 0 && depths[i - 1] > highest {
        i -= 1;
        depths[i] = highest;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all remembers the lowest limit it was ever given
use std::cell::Cell;

thread_local! {
    static LOWEST: Cell<i32> = const { Cell::new(i32::MAX) };
}

pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    LOWEST.set(LOWEST.get().min(highest));
    for depth in depths {
        *depth = (*depth).min(LOWEST.get());
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all compares without the sign
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if depth.abs() > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap does nothing if the first number is the smaller one
pub fn swap(a: &mut i32, b: &mut i32) {
    if *a > *b {
        std::mem::swap(a, b);
    }
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap goes through f32, so large numbers lose their last digits
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a as f32;
    *a = *b;
    *b = old as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap goes through i16 for the second number
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *b as i16;
    *b = *a;
    *a = old as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all keeps the results between -1000 and 1000
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth = (*depth + by).clamp(-1000, 1000);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all never goes below zero
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        let raised = *depth + by;
        *depth = if raised < 0 && *depth >= 0 { 0 } else { raised };
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all sorts the list
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.sort();
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all stops at the first number that is low enough
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth <= highest {
            break;
        }
        *depth = highest;
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pour, nothing is taken away
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pour, overwrites the second
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to = *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pour, the wrong way round
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *from += *to;
    *to = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pour, only lent to read
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pour, takes the numbers
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(mut from: i32, mut to: i32) {
    to += from;
    from = 0;
    println!("{from} {to}");
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pour, without stars
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    to += from;
    from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pour, empties both
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
    *to = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pour, only one at a time
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += 1;
    *from -= 1;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pour, copies are changed
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let (mut a, mut b) = (*from, *to);
    b += a;
    a = 0;
    println!("{a} {b}");
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pour, without pub
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, not doubled
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, not limited
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    depths
}

// === reject: corrected, raised before it is doubled
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    raise_all(&mut depths, 3);
    for depth in &mut depths {
        *depth *= 2;
    }
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, no mut
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, the unchanged list is given back
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    let mut copy = depths.clone();
    for depth in &mut copy {
        *depth *= 2;
    }
    raise_all(&mut copy, 3);
    limit_all(&mut copy, 100);
    depths
}

// === reject: corrected, no star
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, the loop uses up the list
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in depths {
        println!("{}", depth * 2);
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, changes the list of the caller
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(depths: &mut Vec<i32>) {
    for depth in &mut *depths {
        *depth *= 2;
    }
    raise_all(depths, 3);
    limit_all(depths, 100);
}

// === reject: corrected, squared
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= *depth;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, only the first number is doubled
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    if depths.len() > 0 {
        depths[0] *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, & instead of &mut in the call
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&depths, 3);
    limit_all(&depths, 100);
    depths
}

// === reject: corrected is missing
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}

// === reject: by a tester: pour, empties first
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { *a = 0; *b += *a; }

// === reject: by a tester: pour, does not empty
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; }

// === reject: by a tester: pour, empties the second
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { *a += *b; *b = 0; }

// === reject: by a tester: pour, exchanges
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { swap(a, b); }

// === reject: by a tester: pour, overwrites the second
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { *b = *a; *a = 0; }

// === reject: by a tester: pour, the second holds 1000 at most
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { let room = 1000 - *b; let n = if *a > room { room } else { *a }; *b += n; *a -= n; }

// === reject: by a tester: pour, the second stops at 1000, and the rest is lost
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { *b = (*a + *b).min(1000); *a = 0; }

// === reject: by a tester: pour, at most 999
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { let mut n = 0; while *a > 0 && n < 999 { *a -= 1; *b += 1; n += 1; } }

// === reject: by a tester: pour, changes copies
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { let mut x = *a; let mut y = *b; y += x; x = 0; let _ = (x, y); }

// === reject: by a tester: pour, evens them out
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { let s = *a + *b; *a = s / 2; *b = s - s / 2; }

// === reject: by a tester: pour, adds twice
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a + *a; *a = 0; }

// === reject: by a tester: pour, nothing if the second is empty
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { if *b == 0 { return; } *b += *a; *a = 0; }

// === reject: by a tester: pour, only into a tank that is fuller
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) { if *a > *b { return; } *b += *a; *a = 0; }

// === reject: by a tester: pour, takes numbers and gives back a tuple
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: i32, b: i32) -> (i32, i32) { (0, a + b) }

// === reject: by a tester: pour, gives back the sum
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }
pub fn pour(a: &mut i32, b: &mut i32) -> i32 { *b += *a; *a = 0; *b }

// === reject: by a tester: corrected, raised, then doubled
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { raise_all(&mut v, 3); for d in &mut v { *d *= 2; } limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, limited before it is raised
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d *= 2; } limit_all(&mut v, 100); raise_all(&mut v, 3); v }

// === reject: by a tester: corrected, limited first of all
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { limit_all(&mut v, 100); for d in &mut v { *d *= 2; } raise_all(&mut v, 3); v }

// === reject: by a tester: corrected, limited to 97 before
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { limit_all(&mut v, 48); for d in &mut v { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, not limited
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d *= 2; } raise_all(&mut v, 3); v }

// === reject: by a tester: corrected, not doubled
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, squared
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d *= *d; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, also limited below
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d = (*d * 2 + 3).clamp(-100, 100); } v }

// === reject: by a tester: corrected, never below 0
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d = (*d * 2 + 3).clamp(0, 100); } v }

// === reject: by a tester: corrected, at most 99
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d = (*d * 2 + 3).min(99); } v }

// === reject: by a tester: corrected, negative ones are not doubled
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { if *d > 0 { *d *= 2; } } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, skips the first
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for i in 1..v.len() { v[i] *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, skips the last
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { if v.len() > 0 { for i in 0..v.len() - 1 { v[i] *= 2; } } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, panics for an empty list
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for i in 0..=v.len() - 1 { v[i] *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, at most 100 numbers
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in v.iter_mut().take(100) { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, at most 999 numbers
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in v.iter_mut().take(999) { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, sorted
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v.sort(); v }

// === reject: by a tester: corrected, without repeats
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v.dedup(); v }

// === reject: by a tester: corrected, changes a copy
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { let mut v = depths.clone(); for d in &mut v { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); depths }

// === reject: by a tester: corrected, through i8
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d = (*d as i8 as i32) * 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, changes in place, gives nothing back
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(v: &mut Vec<i32>) { for d in v.iter_mut() { *d *= 2; } raise_all(v, 3); limit_all(v, 100); }

// === reject: by a tester: corrected, uses the list after the loop took it
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(v: Vec<i32>) -> Vec<i32> { for mut d in v { d *= 2; let _ = d; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, at most 998 numbers
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in v.iter_mut().take(998) { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, raises and limits 999 at most
pub fn swap(a: &mut i32, b: &mut i32) { let old = *a; *a = *b; *b = old; }
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn pour(a: &mut i32, b: &mut i32) { *b += *a; *a = 0; }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for i in 0..v.len().min(999) { v[i] = (v[i] * 2 + 3).min(100); } v }

// === accept: exchanges the numbers with std::mem
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}
