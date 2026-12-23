// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: keeps the second number instead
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: keeps both numbers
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: borrows again in every loop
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: counts positions with while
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: builds a new list and puts it in place of the old one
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: changes a clone and hands it over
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: empties the list and fills it again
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: with for_each and min
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    depths.iter_mut().for_each(|d| *d += by);
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.iter_mut().for_each(|d| *d = (*d).min(highest));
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: goes down by one until it fits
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: calculates in a larger type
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === reject: changes nothing in the start
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    todo!()
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    todo!()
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: subtracts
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: adds only a positive amount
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: adds the size of the amount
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: leaves out the first number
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: leaves out the last number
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: goes one position too far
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: gives up after 255 numbers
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: adds the raised numbers at the end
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: changes copies of the numbers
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: puts the raised list in a new variable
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: pushes while going through the list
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: adds to the reference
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: makes every number the highest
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: takes the larger of the two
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: removes what is too high
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.retain(|d| *d <= highest);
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: sorts the list as well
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: treats a limit below 0 as 0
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: turns what is too high into 0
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: compares a reference with a number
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: mem::swap, iter_mut with for_each, and min
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    depths.iter_mut().for_each(|depth| *depth += by);
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.iter_mut().for_each(|depth| *depth = highest.min(*depth));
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: puts a whole new list in the place of the old one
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: swap with exclusive or, limit with a calculation instead of if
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: swap with plus and minus that wrap around on purpose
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: swap adds in i64, the lists are counted up and down in steps of one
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: mem::replace and mem::take
use std::mem;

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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: recursion with split_first_mut and halves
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: takes numbers off at the front and puts them back at the end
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: looks for the next number that is too high until there is none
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: calculates in i16, which is large enough for the lists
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: goes through f64, which holds every i32 exactly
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: clamp with the lowest number that the text allows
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: checks the limits from the text with assert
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: a function that takes a closure does the work for both lists
fn change_each(depths: &mut Vec<i32>, change: impl Fn(i32) -> i32) {
    for depth in depths {
        *depth = change(*depth);
    }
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

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    River { depths }.each(|depth| depth.raise(by));
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let mut river = River { depths };
    river.each(|depth| depth.limit(highest));
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: Cell::from_mut and shared access
use std::cell::Cell;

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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: unsafe with raw pointers, but correct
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: retain_mut that keeps everything, and splice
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: writes the numbers as text and reads them back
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: prints what it does along the way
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: limit_all is made of raise_all: shifts the list, cuts at 0, shifts back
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: mem::swap by its path, iter_mut and min
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    depths.iter_mut().for_each(|depth| *depth += by)
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.iter_mut().for_each(|depth| *depth = highest.min(*depth))
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: exchange with xor, which works for every i32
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: sum and difference with wrapping arithmetic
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: exchange through a sum in an f64, which holds every sum of two i32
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: tuple on both sides and a completely new list put in place
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    *depths = depths.iter().map(|depth| depth + by).collect();
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    let old = std::mem::take(depths);
    for depth in old {
        depths.push(if depth > highest { highest } else { depth });
    }
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: no_std with alloc and core::mem::replace
#![no_std]
extern crate alloc;
use alloc::vec::Vec;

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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: one step at a time, up or down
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: raw pointers and unsafe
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: recursion over split_first_mut and mutable slice patterns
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: changes a sorted list of places and leaves the order alone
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === accept: the numbers travel as text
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: a match and a multiplication with a truth value, with odd formatting
/// Not `todo!()` any more.
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for &mut ref mut depth in depths { *depth=match by{0=>*depth,by=>by+*depth}; println!("error[E0502]: {depth}"); }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths { *depth -= (*depth - highest) * (*depth > highest) as i32; }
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    depths.iter().map(|depth| (depth * 2 + 3).min(100)).collect()
}

// === accept: corrected, iter_mut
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in depths.iter_mut() {
        *depth = *depth * 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    return depths;
}

// === accept: corrected, everything in one loop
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
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }

// === accept: by a tester: corrected, a mut parameter
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for depth in &mut depths { *depth *= 2; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }

// === accept: by a tester: corrected, moved into a mut variable
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { let mut list = depths; for i in 0..list.len() { list[i] = list[i] * 2; } raise_all(&mut list, 3); limit_all(&mut list, 100); return list; }

// === accept: by a tester: corrected, iter_mut
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for n in v.iter_mut() { *n += *n; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === accept: by a tester: corrected, a new list
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { let mut out = Vec::new(); for d in depths { out.push(d * 2); } raise_all(&mut out, 3); limit_all(&mut out, 100); out }

// === accept: by a tester: corrected, map
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { depths.into_iter().map(|d| (d * 2 + 3).min(100)).collect() }

// === accept: by a tester: corrected, everything in one loop
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { for d in &mut depths { *d = *d * 2 + 3; if *d > 100 { *d = 100; } } depths }

// === accept: by a tester: corrected, a reference in a variable, lent on
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { let list = &mut depths; for i in 0..list.len() { list[i] *= 2; } raise_all(list, 3); limit_all(list, 100); depths }

// === accept: by a tester: corrected, shadowed as mut
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { let mut depths = depths; for d in &mut depths { *d <<= 1; } raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }

// === accept: by a tester: corrected, limited first, by thinking
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { limit_all(&mut depths, 49); for d in &mut depths { *d *= 2; } raise_all(&mut depths, 3); for (i, d) in depths.clone().into_iter().enumerate() { if d == 101 { depths[i] = 100; } } depths }

// === accept: by a tester: corrected, with helper functions of its own
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
fn double_all(list: &mut Vec<i32>) { for n in list { *n *= 2; } }
pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> { double_all(&mut depths); raise_all(&mut depths, 3); limit_all(&mut depths, 100); depths }

// === accept: by a tester: corrected, raise_all in between, one by one
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { let mut all = Vec::new(); for d in depths { let mut one = vec![d * 2]; raise_all(&mut one, 3); limit_all(&mut one, 100); all.push(one[0]); } all }

// === reject: swap adds with saturating_add, so a large sum is cut off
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all does nothing for a negative by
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all always goes up, even if by is negative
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all changes a copy of the list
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all puts the new numbers behind the old ones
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all goes from 0 to len() - 1 inclusive and fails for an empty list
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all stops at 0, as if a depth could not be negative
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all looks up the place by value and hits the first of two equal numbers twice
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all skips the number 0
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all makes by an i8 first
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all removes the numbers that are too high
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.retain(|depth| *depth <= highest);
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all compares the size without the sign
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all compares as u32, so negative numbers look very high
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all lets a number pass that is 1 too high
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all changes only the first number that is too high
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all sorts the list, so the order changes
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all counts down 1000 times at most, but the distance can be 2000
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all thinks that a limit of 0 means no limit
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all looks at the first 256 numbers only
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all does not let a number be lower than 0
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: does not compile, the star is missing in raise_all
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: does not compile, limit_all goes through the list with & only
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: does not compile, raise_all uses the list again after the loop has taken it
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all changes a copy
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all stops after 255 numbers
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all takes by as an i8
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all finds each number by its value and hits an equal one before it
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all does not touch the last number and crashes for an empty list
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all takes the higher numbers out
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.retain(|depth| *depth <= highest);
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all does nothing for a limit of 0 or less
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all sorts to find the high numbers and leaves the list sorted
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all compares without the sign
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: swap goes through f32, so large numbers lose their last digits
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all keeps the results between -1000 and 1000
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: raise_all never goes below zero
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all sorts the list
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: limit_all stops at the first number that is low enough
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, not doubled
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, not limited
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    depths
}

// === reject: corrected, raised before it is doubled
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    raise_all(&mut depths, 3);
    for depth in &mut depths {
        *depth *= 2;
    }
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, no mut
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, the unchanged list is given back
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, the loop uses up the list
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in depths {
        println!("{}", depth * 2);
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, changes the list of the caller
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

pub fn corrected(depths: &mut Vec<i32>) {
    for depth in &mut *depths {
        *depth *= 2;
    }
    raise_all(depths, 3);
    limit_all(depths, 100);
}

// === reject: corrected, squared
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= *depth;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, only the first number is doubled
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

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    if depths.len() > 0 {
        depths[0] *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}

// === reject: corrected, & instead of &mut in the call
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

// === reject: by a tester: corrected, raised, then doubled
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { raise_all(&mut v, 3); for d in &mut v { *d *= 2; } limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, limited before it is raised
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d *= 2; } limit_all(&mut v, 100); raise_all(&mut v, 3); v }

// === reject: by a tester: corrected, limited first of all
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { limit_all(&mut v, 100); for d in &mut v { *d *= 2; } raise_all(&mut v, 3); v }

// === reject: by a tester: corrected, limited to 97 before
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { limit_all(&mut v, 48); for d in &mut v { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, not limited
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d *= 2; } raise_all(&mut v, 3); v }

// === reject: by a tester: corrected, not doubled
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, squared
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d *= *d; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, also limited below
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d = (*d * 2 + 3).clamp(-100, 100); } v }

// === reject: by a tester: corrected, never below 0
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d = (*d * 2 + 3).clamp(0, 100); } v }

// === reject: by a tester: corrected, at most 99
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d = (*d * 2 + 3).min(99); } v }

// === reject: by a tester: corrected, negative ones are not doubled
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { if *d > 0 { *d *= 2; } } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, skips the first
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for i in 1..v.len() { v[i] *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, skips the last
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { if v.len() > 0 { for i in 0..v.len() - 1 { v[i] *= 2; } } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, panics for an empty list
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for i in 0..=v.len() - 1 { v[i] *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, at most 100 numbers
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in v.iter_mut().take(100) { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, at most 999 numbers
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in v.iter_mut().take(999) { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, sorted
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v.sort(); v }

// === reject: by a tester: corrected, without repeats
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v.dedup(); v }

// === reject: by a tester: corrected, changes a copy
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(depths: Vec<i32>) -> Vec<i32> { let mut v = depths.clone(); for d in &mut v { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); depths }

// === reject: by a tester: corrected, through i8
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in &mut v { *d = (*d as i8 as i32) * 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, changes in place, gives nothing back
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(v: &mut Vec<i32>) { for d in v.iter_mut() { *d *= 2; } raise_all(v, 3); limit_all(v, 100); }

// === reject: by a tester: corrected, uses the list after the loop took it
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(v: Vec<i32>) -> Vec<i32> { for mut d in v { d *= 2; let _ = d; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, at most 998 numbers
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for d in v.iter_mut().take(998) { *d *= 2; } raise_all(&mut v, 3); limit_all(&mut v, 100); v }

// === reject: by a tester: corrected, raises and limits 999 at most
pub fn raise_all(depths: &mut Vec<i32>, by: i32) { for d in depths { *d += by; } }
pub fn limit_all(depths: &mut Vec<i32>, highest: i32) { for d in depths { if *d > highest { *d = highest; } } }
pub fn corrected(mut v: Vec<i32>) -> Vec<i32> { for i in 0..v.len().min(999) { v[i] = (v[i] * 2 + 3).min(100); } v }

// === accept: an earlier solution, solution-positions.rs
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

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    let mut mine = depths;
    for i in 0..mine.len() {
        mine[i] *= 2;
    }
    raise_all(&mut mine, 3);
    limit_all(&mut mine, 100);
    mine
}
