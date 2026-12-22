// === accept: count converted before the loop
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count as i32 {
        list.push(of * i);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === accept: counting from 0 and adding 1
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 0..count {
        list.push((i as i32 + 1) * of);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === accept: adding instead of multiplying
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut value = 0;
    for _ in 0..count {
        value += of;
        list.push(value);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === accept: as long as the list is too short
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list: Vec<i32> = Vec::new();
    while list.len() < count {
        list.push(of * (list.len() as i32 + 1));
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === accept: vec! with zeros, then filled in
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![0; count];
    for i in 0..count {
        list[i] = of * (i as i32 + 1);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === accept: a chain with map
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (1..=count as i32).map(|i| i * of).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut sum = 0;
    numbers.into_iter().map(|n| { sum += n; sum }).collect()
}

// === accept: a range with steps
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    (of..).step_by(of as usize).take(count).collect()
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === accept: return with a semicolon
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    return list;
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === accept: positions instead of values
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for i in 0..numbers.len() {
        sum += numbers[i];
        totals.push(sum);
    }
    totals
}

// === accept: the last total plus the next number
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals: Vec<i32> = Vec::new();
    for i in 0..numbers.len() {
        if i == 0 {
            totals.push(numbers[0]);
        } else {
            totals.push(totals[i - 1] + numbers[i]);
        }
    }
    totals
}

// === accept: a sum from the start for each position
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for end in 1..=numbers.len() {
        let mut sum = 0;
        for i in 0..end {
            sum += numbers[i];
        }
        totals.push(sum);
    }
    totals
}

// === accept: changed in place through a new name
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = numbers;
    for i in 1..totals.len() {
        totals[i] = totals[i - 1] + totals[i];
    }
    totals
}

// === accept: borrowing in the loop
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in &numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === accept: the empty list as a case of its own
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    if count == 0 {
        return vec![];
    }
    let mut list = vec![of];
    for i in 1..count {
        list.push(list[i - 1] + of);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    if numbers.len() == 0 {
        return numbers;
    }
    let mut totals = vec![numbers[0]];
    for i in 1..numbers.len() {
        totals.push(totals[i - 1] + numbers[i]);
    }
    totals
}

// === reject: one multiple too many
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count + 1 {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: powers instead of multiples
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut value = 1;
    for _ in 0..count.min(4) {
        value *= of;
        list.push(value);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: the number repeated
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    vec![of; count]
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: backwards
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in (1..=count).rev() {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: multiples up to count
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    let mut value = of;
    while value <= count as i32 {
        list.push(value);
        value += of;
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: ten at most
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count.min(10) {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: crashes when count is 0
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![of];
    for i in 1..=count - 1 {
        list.push(of * (i as i32 + 1));
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: a semicolon after the list
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list;
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: the numbers unchanged
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    numbers
}

// === reject: each number doubled
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for number in numbers {
        totals.push(number + number);
    }
    totals
}

// === reject: only two neighbours added
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    for i in 0..numbers.len() {
        if i == 0 {
            totals.push(numbers[i]);
        } else {
            totals.push(numbers[i - 1] + numbers[i]);
        }
    }
    totals
}

// === reject: one item longer, with a 0 at the start
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = vec![0];
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: negative numbers left out
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        if number > 0 {
            sum += number;
        }
        totals.push(sum);
    }
    totals
}

// === reject: equal neighbours merged
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals.dedup();
    totals
}

// === reject: summed from the end
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for i in (0..numbers.len()).rev() {
        sum += numbers[i];
        totals.push(sum);
    }
    totals
}

// === reject: never below 0
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum = (sum + number).max(0);
        totals.push(sum);
    }
    totals
}

// === reject: one hundred at most
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers.into_iter().take(100) {
        sum += number;
        totals.push(sum);
    }
    totals
}

// === reject: the list used after the loop
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    println!("{}", numbers.len());
    totals
}
