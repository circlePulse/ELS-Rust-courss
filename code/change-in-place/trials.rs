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
